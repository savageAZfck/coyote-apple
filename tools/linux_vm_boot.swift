// linux_vm_boot — headless arm64 Linux VM runner using Apple's
// Virtualization.framework. Boots a kernel + initramfs, forwards the
// virtio serial console to stdout, and exits when the guest powers off
// or the timeout expires.
//
// Usage: linux_vm_boot <kernel> <initramfs> [timeout-seconds] [--rosetta]
//
// Built and ad-hoc signed with com.apple.security.virtualization by
// tools/linux_vm_verify.sh. Host-only build helper; not shipped.

import Foundation
import Virtualization

func fail(_ msg: String, _ code: Int32 = 2) -> Never {
    FileHandle.standardError.write(("linux_vm_boot: " + msg + "\n").data(using: .utf8)!)
    exit(code)
}

let args = Array(CommandLine.arguments.dropFirst())
guard args.count >= 2 else {
    fail("usage: linux_vm_boot <kernel> <initramfs> [timeout-seconds] [--rosetta]")
}
let kernelURL = URL(fileURLWithPath: args[0])
let initrdURL = URL(fileURLWithPath: args[1])
let timeout = args.count >= 3 ? (Double(args[2]) ?? 180.0) : 180.0
let wantRosetta = args.contains("--rosetta")

guard FileManager.default.fileExists(atPath: kernelURL.path) else {
    fail("kernel not found: \(kernelURL.path)")
}
guard FileManager.default.fileExists(atPath: initrdURL.path) else {
    fail("initramfs not found: \(initrdURL.path)")
}

final class VMDelegate: NSObject, VZVirtualMachineDelegate {
    let sem = DispatchSemaphore(value: 0)
    let outLock = NSLock()
    var stopped = false
    func guestDidStop(_ vm: VZVirtualMachine) {
        outLock.lock(); stopped = true; outLock.unlock()
        sem.signal()
    }
    func virtualMachine(_ vm: VZVirtualMachine, didStopWithError error: Error) {
        FileHandle.standardError.write(("linux_vm_boot: guest stopped: \(error)\n").data(using: .utf8)!)
        outLock.lock(); stopped = true; outLock.unlock()
        sem.signal()
    }
}

let config = VZVirtualMachineConfiguration()
let boot = VZLinuxBootLoader(kernelURL: kernelURL)
boot.initialRamdiskURL = initrdURL
boot.commandLine = "console=hvc0 rdinit=/init quiet loglevel=3 panic=-1"
config.bootLoader = boot
config.cpuCount = 2
config.memorySize = 512 * 1024 * 1024

let serial = VZVirtioConsoleDeviceSerialPortConfiguration()
let pipe = Pipe()
serial.attachment = VZFileHandleSerialPortAttachment(
    fileHandleForReading: nil,
    fileHandleForWriting: pipe.fileHandleForWriting)
config.serialPorts = [serial]

var rosettaEnabled = false
if wantRosetta {
    let avail = VZLinuxRosettaDirectoryShare.availability
    if avail == .installed {
        do {
            let share = try VZLinuxRosettaDirectoryShare()
            let fs = VZVirtioFileSystemDeviceConfiguration(tag: "rosetta")
            fs.share = share
            config.directorySharingDevices = [fs]
            rosettaEnabled = true
        } catch {
            FileHandle.standardError.write("linux_vm_boot: rosetta share failed: \(error)\n".data(using: .utf8)!)
        }
    } else {
        FileHandle.standardError.write("linux_vm_boot: rosetta availability=\(avail.rawValue)\n".data(using: .utf8)!)
    }
}
FileHandle.standardError.write("linux_vm_boot: rosetta=\(rosettaEnabled)\n".data(using: .utf8)!)

do {
    try config.validate()
} catch {
    fail("configuration invalid: \(error)")
}

let delegate = VMDelegate()
let vm = VZVirtualMachine(configuration: config, queue: .main)
vm.delegate = delegate

// Forward guest serial output.
pipe.fileHandleForWriting.closeFile()
let reader = pipe.fileHandleForReading
reader.readabilityHandler = { h in
    let d = h.availableData
    if d.isEmpty {
        h.readabilityHandler = nil
        return
    }
    FileHandle.standardOutput.write(d)
}

DispatchQueue.main.asyncAfter(deadline: .now() + timeout) {
    delegate.outLock.lock()
    let done = delegate.stopped
    delegate.outLock.unlock()
    if !done {
        FileHandle.standardError.write("linux_vm_boot: timeout after \(timeout)s\n".data(using: .utf8)!)
        vm.stop { _ in exit(3) }
    }
}

vm.start { result in
    if case .failure(let err) = result {
        fail("start failed: \(err)")
    }
}

// Run the main queue until the guest stops.
DispatchQueue.main.asyncAfter(deadline: .now() + timeout + 5) {
    delegate.outLock.lock()
    let done = delegate.stopped
    delegate.outLock.unlock()
    if !done { exit(3) }
}
while delegate.stopped == false && RunLoop.main.run(mode: .default, before: Date(timeIntervalSinceNow: 0.2)) {
}
// Give the pipe reader a moment to drain.
usleep(300_000)
exit(0)
