class CoyoteApple < Formula
  desc "Apple-silicon engine and toolchain for the Coyote language"
  homepage "https://github.com/savageAZfck/coyote-apple"
  url "https://github.com/savageAZfck/coyote-apple/releases/download/v0.1.0/coyote-apple-0.1.0-arm64-apple-darwin.tar.gz"
  sha256 "e47657390709ad766fd2243d7f5aa3237ffba73d24a1c43ecc3849fb7385db9d"
  license :cannot_represent # Source-available proprietary license with commercial-use restrictions; see LICENSE.

  depends_on arch: :arm64
  depends_on :macos

  def install
    bin.install "bin/coyote-apple", "bin/verify_proof"
    prefix.install "LICENSE", "README.md", "SHA256SUMS"
  end

  post_install_steps do
    run "/bin/chmod", args: ["u+w", "{{bin}}/coyote-apple", "{{bin}}/verify_proof"]
    run "/usr/bin/xattr", args: ["-cr", "{{bin}}/coyote-apple"]
    run "/usr/bin/xattr", args: ["-cr", "{{bin}}/verify_proof"]
    run "/usr/bin/codesign", args: ["--force", "--sign", "-", "--timestamp=none", "{{bin}}/coyote-apple"]
    run "/usr/bin/codesign", args: ["--force", "--sign", "-", "--timestamp=none", "{{bin}}/verify_proof"]
    run "/bin/chmod", args: ["a-w", "{{bin}}/coyote-apple", "{{bin}}/verify_proof"]
  end

  def caveats
    <<~EOS
      coyote-apple is source-available under a proprietary license with
      commercial-use restrictions. See #{prefix}/LICENSE. Homebrew cannot
      represent this license, so it is shown as :cannot_represent.

      The binaries are ad-hoc signed because this distribution has no Apple
      Developer ID and is not notarized. macOS Gatekeeper may show a warning
      on first run. The post-install step strips quarantine attributes and
      re-signs both binaries locally.

      This prebuilt arm64 package needs no Python, LLVM, Clang, or Xcode to
      install or run. It does not phone home: it sends no telemetry and makes
      no update checks. Network commands run only when you invoke them
      explicitly.
    EOS
  end

  test do
    system "/usr/bin/codesign", "--verify", "--strict", bin/"coyote-apple"
    system "/usr/bin/codesign", "--verify", "--strict", bin/"verify_proof"

    cap_file = testpath/"cap.cy"
    cap_file.write <<~CY
      cap print
      fn main() -> i64 {
        0
      }
    CY
    output = shell_output("#{bin}/coyote-apple caps #{cap_file} --deny print 2>&1", 1)
    assert_match "cap violations", output
    assert_match "'print' is denied", output
    output = shell_output("#{bin}/coyote-apple caps #{cap_file} --deny=print 2>&1", 1)
    assert_match "cap violations", output
    assert_match "'print' is denied", output

    rev_file = testpath/"rev.cy"
    rev_file.write <<~CY
      rev host fn inc(x: i64) -> i64 {
        var v = x;
        v += 1;
        return v;
      }
    CY
    output = shell_output("#{bin}/coyote-apple revcheck #{rev_file} --tol 0 --json")
    assert_match '"max_diff":0.000000', output
    assert_match '"verdict":"pass"', output

    Dir.chdir(prefix) do
      output = shell_output("/usr/bin/shasum -a 256 -c SHA256SUMS")
      %w[LICENSE README.md bin/coyote-apple bin/verify_proof].each do |file|
        assert_match "#{file}: OK", output
      end
    end
  end
end
