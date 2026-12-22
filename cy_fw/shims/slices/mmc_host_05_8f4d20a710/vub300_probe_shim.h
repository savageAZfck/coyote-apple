/* linux_kernel_shim.h — minimal deterministic kernel type/accessor shim for
 * cy-fw. Never modifies frozen upstream C. MMIO/DMA/IRQ/slab hooks are
 * deterministic and fault-injectable; generated per-case stubs live under
 * shims/generated/<case_id>/.
 */
#ifndef CY_FW_LINUX_KERNEL_SHIM_H
#define CY_FW_LINUX_KERNEL_SHIM_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <string.h>

typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef uint64_t u64;
typedef int8_t s8;
typedef int16_t s16;
typedef int32_t s32;
typedef int64_t s64;
typedef uint8_t __u8;
typedef uint16_t __u16;
typedef uint32_t __u32;
typedef uint64_t __u64;
typedef int8_t __s8;
typedef int16_t __s16;
typedef int32_t __s32;
typedef int64_t __s64;
typedef uint16_t __le16;
typedef uint32_t __le32;
typedef uint64_t __le64;
typedef uint16_t __be16;
typedef uint32_t __be32;
typedef uint64_t __be64;
typedef uint16_t __virtio16;
typedef uint32_t __virtio32;
typedef uint64_t __virtio64;
typedef uint64_t dma_addr_t;
typedef uint64_t phys_addr_t;
typedef uint64_t resource_size_t;
typedef uint64_t ktime_t;
typedef uint64_t gfp_t;
typedef int64_t loff_t;
typedef unsigned int uint;
typedef unsigned long ulong;
typedef uint16_t umode_t;
typedef uint32_t dev_t;
typedef uint32_t irqreturn_t;

#define __user
#define __iomem
#define __force
#define __bitwise
#define __rcu
#define __percpu
#define __ro_after_init
#define __init
#define __exit
#define __must_check
#define __maybe_unused
#define __always_inline inline
#define noinline
#define asmlinkage
#define notrace
#define __visible
#define __weak
#define __packed __attribute__((packed))
#define __aligned(x) __attribute__((aligned(x)))
#define __cacheline_aligned
#define ____cacheline_aligned_in_smp
#define __read_mostly
#define __printf(a, b) __attribute__((format(printf, a, b)))
#define __section(x)
#define __attribute_const__
#define inline_fn inline

#ifndef likely
#define likely(x) (x)
#define unlikely(x) (x)
#endif
#define __branch_check__(x, expect) (x)

/* Basic helpers used throughout drivers. */
#define ARRAY_SIZE(a) (sizeof(a) / sizeof((a)[0]))
#define DIV_ROUND_UP(n, d) (((n) + (d) - 1) / (d))
#define DIV_ROUND_CLOSEST(n, d) (((n) + (d) / 2) / (d))
#define ALIGN(x, a) (((x) + ((a) - 1)) & ~((a) - 1))
#define IS_ALIGNED(x, a) (((x) & ((a) - 1)) == 0)
#define BIT(nr) (1UL << (nr))
#define BIT_ULL(nr) (1ULL << (nr))
#define GENMASK(h, l) (((~0UL) << (l)) & (~0UL >> (sizeof(unsigned long) * 8 - 1 - (h))))
#define GENMASK_ULL(h, l) (((~0ULL) << (l)) & (~0ULL >> (64 - 1 - (h))))
#define FIELD_GET(mask, reg) (((reg) & (mask)) >> __builtin_ctzll(mask))
#define FIELD_PREP(mask, val) (((val) << __builtin_ctzll(mask)) & (mask))
#define lower_32_bits(n) ((u32)((n) & 0xffffffff))
#define upper_32_bits(n) ((u32)(((n) >> 16) >> 16))
#define min(a, b) ((a) < (b) ? (a) : (b))
#define max(a, b) ((a) > (b) ? (a) : (b))
#define min_t(t, a, b) ((t)(a) < (t)(b) ? (t)(a) : (t)(b))
#define max_t(t, a, b) ((t)(a) > (t)(b) ? (t)(a) : (t)(b))
#define clamp(v, lo, hi) min(max((v), (lo)), (hi))
#define clamp_t(t, v, lo, hi) min_t(t, max_t(t, (v), (lo)), (hi))
#define roundup(x, y) (DIV_ROUND_UP(x, y) * (y))
#define round_down(x, y) ((x) / (y) * (y))
#define PAGE_SIZE 4096UL
#define PAGE_SHIFT 12
#define PAGE_MASK (~(PAGE_SIZE - 1UL))
#define SZ_1K 0x00000400
#define SZ_4K 0x00001000
#define SZ_8K 0x00002000
#define SZ_16K 0x00004000
#define SZ_32K 0x00008000
#define SZ_64K 0x00010000
#define SZ_128K 0x00020000
#define SZ_1M 0x00100000
#define SZ_16M 0x01000000
#define SZ_64M 0x04000000
#define SZ_256M 0x10000000

#define container_of(ptr, type, member) \
    ((type *)((char *)(ptr) - offsetof(type, member)))
#define READ_ONCE(x) (x)
#define WRITE_ONCE(x, v) ((x) = (v))
#define smp_load_acquire(x) (x)
#define smp_store_release(x, v) ((x) = (v))
#define barrier() __asm__ __volatile__("" ::: "memory")
#define mb() barrier()
#define rmb() barrier()
#define wmb() barrier()
#define dma_mb() barrier()
#define dma_rmb() barrier()
#define dma_wmb() barrier()
#define smp_mb() barrier()
#define smp_rmb() barrier()
#define smp_wmb() barrier()

/* Endianness: deterministic little-endian view for the M4 host. */
#define cpu_to_le16(x) ((__le16)(u16)(x))
#define cpu_to_le32(x) ((__le32)(u32)(x))
#define cpu_to_le64(x) ((__le64)(u64)(x))
#define le16_to_cpu(x) ((u16)(__le16)(x))
#define le32_to_cpu(x) ((u32)(__le32)(x))
#define le64_to_cpu(x) ((u64)(__le64)(x))
#define cpu_to_be16(x) ((__be16)(u16)(x))
#define cpu_to_be32(x) ((__be32)(u32)(x))
#define cpu_to_be64(x) ((__be64)(u64)(x))
#define be16_to_cpu(x) ((u16)(__be16)(x))
#define be32_to_cpu(x) ((u32)(__be32)(x))
#define be64_to_cpu(x) ((u64)(__be64)(x))
#define cpu_to_virtio16(vdev, x) cpu_to_le16(x)
#define cpu_to_virtio32(vdev, x) cpu_to_le32(x)
#define cpu_to_virtio64(vdev, x) cpu_to_le64(x)
#define virtio16_to_cpu(vdev, x) le16_to_cpu(x)
#define virtio32_to_cpu(vdev, x) le32_to_cpu(x)
#define virtio64_to_cpu(vdev, x) le64_to_cpu(x)

/* Fault-injectable hook surface. Implementations are generated per case. */
struct cyfw_fault_state {
    u64 mmio_epoch;
    u64 mmio_stuck;
    u64 mmio_torn;
    u64 dma_reorder;
    u64 irq_dropped;
    u64 alloc_fail_step;
};
extern struct cyfw_fault_state cyfw_faults;

u8 cyfw_readb(const volatile void *addr);
u16 cyfw_readw(const volatile void *addr);
u32 cyfw_readl(const volatile void *addr);
u64 cyfw_readq(const volatile void *addr);
void cyfw_writeb(u8 v, volatile void *addr);
void cyfw_writew(u16 v, volatile void *addr);
void cyfw_writel(u32 v, volatile void *addr);
void cyfw_writeq(u64 v, volatile void *addr);

#define readb(a) cyfw_readb((const volatile void *)(a))
#define readw(a) cyfw_readw((const volatile void *)(a))
#define readl(a) cyfw_readl((const volatile void *)(a))
#define readq(a) cyfw_readq((const volatile void *)(a))
#define writeb(v, a) cyfw_writeb((u8)(v), (volatile void *)(a))
#define writew(v, a) cyfw_writew((u16)(v), (volatile void *)(a))
#define writel(v, a) cyfw_writel((u32)(v), (volatile void *)(a))
#define writeq(v, a) cyfw_writeq((u64)(v), (volatile void *)(a))
#define ioread8(a) readb(a)
#define ioread16(a) readw(a)
#define ioread32(a) readl(a)
#define ioread64(a) readq(a)
#define iowrite8(v, a) writeb(v, a)
#define iowrite16(v, a) writew(v, a)
#define iowrite32(v, a) writel(v, a)
#define iowrite64(v, a) writeq(v, a)
#define ioread32be(a) ((u32)__builtin_bswap32(cyfw_readl(a)))
#define iowrite32be(v, a) cyfw_writel((u32)__builtin_bswap32((u32)(v)), (a))
#define ioread64_lo_hi(a) readq(a)
#define iowrite64_lo_hi(v, a) writeq(v, a)
#define readl_poll_timeout(addr, val, cond, delay_us, timeout_us) \
    ((void)(addr), (void)(delay_us), (void)(timeout_us), ((val) = readl(addr)) == 0 ? ((cond) ? 0 : -1) : -1)
#define readl_poll_timeout_atomic(addr, val, cond, delay_us, timeout_us) \
    readl_poll_timeout(addr, val, cond, delay_us, timeout_us)
#define readq_poll_timeout_atomic(addr, val, cond, delay_us, timeout_us) \
    ((void)(delay_us), (void)(timeout_us), ((val) = readq(addr)), (cond) ? 0 : -1)
#define usleep_range(a, b) do { (void)(a); (void)(b); } while (0)
#define udelay(a) do { (void)(a); } while (0)
#define mdelay(a) do { (void)(a); } while (0)
#define msleep(a) do { (void)(a); } while (0)
#define ndelay(a) do { (void)(a); } while (0)

/* Common kernel types and structures (minimal, deterministic). */
typedef struct { volatile int lock; unsigned long flags; } spinlock_t;
typedef struct { unsigned int counter; } atomic_t;
typedef struct { int64_t counter; } atomic64_t;
typedef struct { unsigned int counter; } refcount_t;
typedef struct { int done; } completion_t;
typedef struct { spinlock_t lock; } mutex_t;
typedef struct { int dummy; } rwlock_t;
#define DEFINE_SPINLOCK(x) spinlock_t x = {0, 0}
#define spin_lock(l) ((void)(l))
#define spin_unlock(l) ((void)(l))
#define spin_lock_irq(l) ((void)(l))
#define spin_unlock_irq(l) ((void)(l))
#define spin_lock_irqsave(l, f) do { (void)(l); (f) = 0; } while (0)
#define spin_unlock_irqrestore(l, f) do { (void)(l); (void)(f); } while (0)
#define spin_lock_init(l) ((void)(l))
#define mutex_init(m) ((void)(m))
#define mutex_lock(m) ((void)(m))
#define mutex_unlock(m) ((void)(m))
#define mutex_destroy(m) ((void)(m))
#define init_completion(c) ((void)(c))
#define reinit_completion(c) ((void)(c))
#define complete(c) ((void)(c))
#define wait_for_completion(c) ((void)(c))
#define wait_for_completion_timeout(c, t) ((void)(c), (void)(t), 0)
#define atomic_inc(a) ((void)(a))
#define atomic_dec(a) ((void)(a))
#define atomic_set(a, v) ((void)(a), (void)(v))
#define atomic_read(a) 0
#define atomic64_set(a, v) ((void)(a), (void)(v))
#define atomic64_read(a) 0
#define refcount_set(r, v) ((void)(r), (void)(v))
#define refcount_inc(r) ((void)(r))
#define refcount_dec(r) ((void)(r))
#define refcount_dec_and_test(r) ((void)(r), true)

struct device {
    void *parent;
    const char *init_name;
    void *driver_data;
    u64 *dma_mask;
    u64 coherent_dma_mask;
    int id;
    void *of_node;
};
struct device_driver { const char *name; };
struct kobject { const char *name; };
struct module { int dummy; };
struct work_struct { void (*func)(struct work_struct *); };
struct delayed_work { struct work_struct work; };
struct timer_list { void (*function)(void *); unsigned long expires; };
struct tasklet_struct { void (*func)(unsigned long); unsigned long data; };
struct scatterlist {
    dma_addr_t dma_address;
    unsigned int length;
    unsigned int offset;
    unsigned long page_link;
    u64 dma_length;
};
struct sg_table { struct scatterlist *sgl; unsigned int nents; unsigned int orig_nents; };
struct page { unsigned long flags; };
struct sk_buff { unsigned int len; void *data; struct sk_buff *next; };
struct request { int tag; void *end_io; u64 bio; };
struct blk_mq_hw_ctx { void *driver_data; };
struct blk_mq_tag_set { unsigned int queue_depth; void *driver_data; };
struct bio { int dummy; };
struct kref { int refcount; };
struct list_head { struct list_head *next, *prev; };
struct dma_chan { int dummy; };
struct dma_device { int dummy; };
struct dma_async_tx_descriptor { int dummy; };
struct firmware { const u8 *data; size_t size; };
struct clk { int dummy; };
struct reset_control { int dummy; };
struct gpio_desc { int dummy; };
struct property { int dummy; };
struct fwnode_handle { int dummy; };
struct irq_data { int dummy; };
struct irq_domain { int dummy; };
struct pci_dev { u16 vendor; u16 device; struct device dev; };
struct platform_device { const char *name; int id; struct device dev; };
struct of_device_id { char name[32]; char compatible[128]; };
struct wait_queue_head { int dummy; };
typedef struct wait_queue_head wait_queue_head_t;
struct firmware_description { u32 type; u32 version; };

#define GFP_KERNEL 0x100U
#define GFP_ATOMIC 0x200U
#define GFP_NOWAIT 0x400U
#define GFP_DMA 0x800U
#define __GFP_ZERO 0x1000U
#define kmalloc(s, f) cyfw_kmalloc((s))
#define kzalloc(s, f) cyfw_kzalloc((s))
#define kcalloc(n, s, f) cyfw_kzalloc((size_t)(n) * (size_t)(s))
#define vmalloc(s) cyfw_kmalloc((s))
#define vzalloc(s) cyfw_kzalloc((s))
#define devm_kmalloc(d, s, f) cyfw_kmalloc((s))
#define devm_kzalloc(d, s, f) cyfw_kzalloc((s))
#define kfree(p) cyfw_kfree((p))
#define vfree(p) cyfw_kfree((p))
#define kvfree(p) cyfw_kfree((p))
#define devm_kfree(d, p) cyfw_kfree((p))
void *cyfw_kmalloc(size_t n);
void *cyfw_kzalloc(size_t n);
void cyfw_kfree(const void *p);
#define dma_alloc_coherent(d, s, h, f) cyfw_dma_alloc_coherent((s), (h))
#define dma_free_coherent(d, s, v, h) cyfw_dma_free_coherent((v), (s), (h))
void *cyfw_dma_alloc_coherent(size_t n, dma_addr_t *h);
void cyfw_dma_free_coherent(void *v, size_t n, dma_addr_t h);
#define dma_map_single(d, p, s, dir) cyfw_dma_map_single((p), (s))
#define dma_unmap_single(d, a, s, dir) cyfw_dma_unmap_single((a), (s))
#define dma_map_page(d, p, off, s, dir) cyfw_dma_map_page((s))
#define dma_unmap_page(d, a, s, dir) cyfw_dma_unmap_single((a), (s))
#define dma_map_sg(d, s, n, dir) cyfw_dma_map_sg((n))
#define dma_unmap_sg(d, s, n, dir) cyfw_dma_unmap_sg((n))
#define dma_sync_single_for_cpu(d, a, s, dir) ((void)(a), (void)(s))
#define dma_sync_single_for_device(d, a, s, dir) ((void)(a), (void)(s))
#define DMA_BIDIRECTIONAL 0
#define DMA_TO_DEVICE 1
#define DMA_FROM_DEVICE 2
#define DMA_NONE 3
#define DMA_ATTR_SKIP_CPU_SYNC 1
#define DMA_ATTR_WEAK_ORDERING 2
dma_addr_t cyfw_dma_map_single(void *p, size_t s);
void cyfw_dma_unmap_single(dma_addr_t a, size_t s);
dma_addr_t cyfw_dma_map_page(size_t s);
int cyfw_dma_map_sg(int n);
void cyfw_dma_unmap_sg(int n);
#define sg_set_buf(sg, p, l) do { (sg)->page_link = (unsigned long)(p); (sg)->offset = 0; (sg)->length = (l); } while (0)
#define sg_init_table(sg, n) do { (void)(sg); (void)(n); } while (0)
#define sg_init_one(sg, p, l) sg_set_buf(sg, p, l)
#define sg_nents(sg) 1
#define for_each_sg(sg, s, n, i) for ((i) = 0, (s) = (sg); (i) < (n); (i)++, (s)++)
#define sg_dma_address(s) ((s)->dma_address)
#define sg_dma_len(s) ((s)->dma_length ? (s)->dma_length : (s)->length)
#define sg_set_dma_address(s, a) ((s)->dma_address = (a))
#define sg_dma_mark_bus_address(s) ((void)(s))

#define ERR_PTR(e) ((void *)(intptr_t)(e))
#define PTR_ERR(p) ((long)(intptr_t)(p))
#define IS_ERR(p) ((uintptr_t)(p) >= (uintptr_t)-4095)
#define IS_ERR_OR_NULL(p) ((p) == NULL || IS_ERR(p))
#define IS_ENABLED(x) 0
#define IS_BUILTIN(x) 0
#define IS_MODULE(x) 0
#define IS_REACHABLE(x) 0
#define WARN_ON(c) ((void)(c), 0)
#define WARN_ON_ONCE(c) ((void)(c), 0)
#define WARN(c, fmt, ...) ((void)(c), (void)0)
#define BUG_ON(c) ((void)(c))
#define BUG() do {} while (0)
#define BUILD_BUG_ON(c) ((void)sizeof(char[1 - 2 * !!(c)]))
#define might_sleep() do {} while (0)
#define might_fault() do {} while (0)
#define cond_resched() 0
#define schedule() do {} while (0)
#define msleep_interruptible(x) ((void)(x), 0)
#define pr_err(fmt, ...) do {} while (0)
#define pr_warn(fmt, ...) do {} while (0)
#define pr_info(fmt, ...) do {} while (0)
#define pr_debug(fmt, ...) do {} while (0)
#define pr_notice(fmt, ...) do {} while (0)
#define dev_err(d, fmt, ...) do { (void)(d); } while (0)
#define dev_warn(d, fmt, ...) do { (void)(d); } while (0)
#define dev_info(d, fmt, ...) do { (void)(d); } while (0)
#define dev_dbg(d, fmt, ...) do { (void)(d); } while (0)
#define dev_err_ratelimited(d, fmt, ...) do { (void)(d); } while (0)
#define dev_warn_once(d, fmt, ...) do { (void)(d); } while (0)
#define printk(fmt, ...) do {} while (0)
#define MODULE_LICENSE(x)
#define MODULE_AUTHOR(x)
#define MODULE_DESCRIPTION(x)
#define MODULE_ALIAS(x)
#define MODULE_DEVICE_TABLE(a, b)
#define module_param(name, type, perm)
#define module_param_cb(name, ops, ptr, perm)
#define MODULE_PARM_DESC(name, desc)
#define EXPORT_SYMBOL(x)
#define EXPORT_SYMBOL_GPL(x)
#define MODULE_IMPORT_NS(ns)
#define subsys_initcall(fn)
#define module_init(fn)
#define module_exit(fn)
#define late_initcall(fn)
#define device_initcall(fn)
#define module_platform_driver(x)
#define module_pci_driver(x)
#define platform_driver_register(x) (0)
#define platform_driver_unregister(x) do {} while (0)
#define pci_register_driver(x) (0)
#define pci_unregister_driver(x) do {} while (0)
#define dma_set_mask_and_coherent(d, m) (0)
#define dma_set_mask(d, m) (0)
#define dma_set_coherent_mask(d, m) (0)
#define dmam_alloc_coherent(d, s, h, f) cyfw_dma_alloc_coherent((s), (h))
#define dmam_free_coherent(d, s, v, h) cyfw_dma_free_coherent((v), (s), (h))

#define IRQ_NONE 0
#define IRQ_HANDLED 1
#define IRQ_WAKE_THREAD 2
#define IRQF_SHARED 0x80
#define IRQF_ONESHOT 0x2000
#define IRQF_NO_THREAD 0x10000
#define request_irq(irq, h, f, n, d) (0)
#define request_threaded_irq(irq, h, t, f, n, d) (0)
#define free_irq(irq, d) do { (void)(irq); (void)(d); } while (0)
#define devm_request_irq(d, irq, h, f, n, c) (0)
#define devm_request_threaded_irq(d, irq, h, t, f, n, c) (0)
#define devm_free_irq(d, irq, c) do {} while (0)
#define disable_irq(d) do {} while (0)
#define enable_irq(d) do {} while (0)
#define disable_irq_nosync(d) do {} while (0)
#define synchronize_irq(d) do {} while (0)
#define irq_set_status_flags(i, f) (0)
#define irq_clear_status_flags(i, f) (0)

/* Time/clock helpers. */
#define ktime_get() ((ktime_t)0)
#define ktime_get_ns() 0ULL
#define ktime_get_real_ns() 0ULL
#define ktime_to_ms(k) ((s64)((k) / 1000000))
#define ktime_us_delta(a, b) (0)
#define ktime_add_us(k, u) ((k) + (u) * 1000ULL)
#define ktime_sub(a, b) ((a) - (b))
#define msecs_to_jiffies(m) ((unsigned long)(m))
#define usecs_to_jiffies(u) ((unsigned long)(u))
#define jiffies 0UL
#define HZ 1000
#define time_after(a, b) 0
#define time_before(a, b) 0
#define time_after_eq(a, b) 1

/* List helpers (no-op deterministic). */
#define INIT_LIST_HEAD(l) do { (void)(l); } while (0)
#define list_add(n, h) do { (void)(n); (void)(h); } while (0)
#define list_add_tail(n, h) do { (void)(n); (void)(h); } while (0)
#define list_del(i) do { (void)(i); } while (0)
#define list_del_init(i) do { (void)(i); } while (0)
#define list_empty(h) 1
#define list_for_each_entry(p, h, m) for ((p) = NULL; (p) != NULL; )
#define list_for_each_entry_safe(p, n, h, m) for ((p) = NULL, (n) = NULL; (p) != NULL; )
#define list_first_entry(h, t, m) ((t *)0)

#define dev_name(d) "cyfw"
#define dev_get_drvdata(d) ((d) ? (d)->driver_data : NULL)
#define dev_set_drvdata(d, p) do { if (d) (d)->driver_data = (p); } while (0)
#define dev_to_node(d) 0
#define dev_printk(level, d, fmt, ...) do { (void)(d); } while (0)
#define get_device(d) (d)
#define put_device(d) do { (void)(d); } while (0)
#define device_initialize(d) do { (void)(d); } while (0)
#define device_add(d) (0)
#define device_del(d) do { (void)(d); } while (0)
#define device_register(d) (0)
#define device_unregister(d) do { (void)(d); } while (0)
#define put_device(d) do { (void)(d); } while (0)
#define dma_alloc_attrs(d, s, h, f, a) cyfw_dma_alloc_coherent((s), (h))
#define dma_free_attrs(d, s, v, h, a) cyfw_dma_free_coherent((v), (s), (h))
#define kmem_cache_create(n, s, a, f, c) ((void *)(uintptr_t)(s))
#define kmem_cache_alloc(c, f) cyfw_kzalloc((size_t)(uintptr_t)(c))
#define kmem_cache_free(c, p) cyfw_kfree(p)
#define kmem_cache_destroy(c) do { (void)(c); } while (0)
#define devm_kasprintf(d, f, fmt, ...) ((char *)0)
#define kasprintf(f, fmt, ...) ((char *)0)
#define snprintf(buf, n, fmt, ...) ((void)(buf), (void)(n), 0)
#define scnprintf(buf, n, fmt, ...) ((void)(buf), (void)(n), 0)
#define sprintf(buf, fmt, ...) ((void)(buf), 0)
#define kstrtou32(s, b, v) ((void)(s), (void)(b), (void)(v), -1)
#define kstrtoint(s, b, v) ((void)(s), (void)(b), (void)(v), -1)
#define sysfs_emit(buf, fmt, ...) ((void)(buf), 0)
#define sysfs_emit_at(buf, off, fmt, ...) ((void)(buf), (void)(off), 0)
#define kobject_init_and_add(k, t, p, fmt, ...) (0)
#define kobject_put(k) do { (void)(k); } while (0)
#define kobject_name(k) ((k) ? (k)->name : "")

/* Atomic/bit helpers that compile deterministically. */
#define set_bit(nr, addr) ((void)(nr), (void)(addr))
#define clear_bit(nr, addr) ((void)(nr), (void)(addr))
#define test_bit(nr, addr) ((void)(nr), (void)(addr), 0)
#define test_and_set_bit(nr, addr) ((void)(nr), (void)(addr), 0)
#define test_and_clear_bit(nr, addr) ((void)(nr), (void)(addr), 0)
#define BIT_WORD(nr) ((nr) / 64)
#define BITS_PER_LONG 64
#define spin_lock_bh(l) ((void)(l))
#define spin_unlock_bh(l) ((void)(l))
#define rcu_read_lock() do {} while (0)
#define rcu_read_unlock() do {} while (0)
#define __le16_to_cpup(p) le16_to_cpu(*(p))
#define __le32_to_cpup(p) le32_to_cpu(*(p))
#define __le64_to_cpup(p) le64_to_cpu(*(p))
#define cpu_relax() do {} while (0)
#define virt_wmb() barrier()
#define virt_rmb() barrier()
#define virt_mb() barrier()

/* Generic v3 kernel declaration coverage (blind, no case-specific rules). */
#define fallthrough do {} while (0)
#define __fallthrough do {} while (0)
#ifndef EPERM
#define EPERM 1
#define ENOENT 2
#define ESRCH 3
#define EINTR 4
#define EIO 5
#define ENXIO 6
#define E2BIG 7
#define ENOEXEC 8
#define EBADF 9
#define ECHILD 10
#define EAGAIN 11
#define ENOMEM 12
#define EACCES 13
#define EFAULT 14
#define EBUSY 16
#define EEXIST 17
#define ENODEV 19
#define ENOTDIR 20
#define EISDIR 21
#define EINVAL 22
#define ENFILE 23
#define EMFILE 24
#define ENOTTY 25
#define EFBIG 27
#define ENOSPC 28
#define ESPIPE 29
#define EROFS 30
#define EPIPE 32
#define EDOM 33
#define ERANGE 34
#define EDEADLK 35
#define ENAMETOOLONG 36
#define ENOLCK 37
#define ENOSYS 38
#define ENOTEMPTY 39
#define ELOOP 40
#define EWOULDBLOCK EAGAIN
#define ENOMSG 42
#define EIDRM 43
#define ENOSTR 60
#define ENODATA 61
#define ETIME 62
#define ENOSR 63
#define EREMOTE 66
#define ENOLINK 67
#define EPROTO 71
#define EMULTIHOP 72
#define EBADMSG 74
#define EOVERFLOW 75
#define EILSEQ 84
#define EUSERS 87
#define ENOTSOCK 88
#define EOPNOTSUPP 95
#define EAFNOSUPPORT 97
#define EADDRINUSE 98
#define ECONNRESET 104
#define ENOBUFS 105
#define EISCONN 106
#define ENOTCONN 107
#define ETIMEDOUT 110
#define ECONNREFUSED 111
#define EHOSTUNREACH 113
#define ESHUTDOWN 108
#endif

#ifndef DMA_BIT_MASK
#define DMA_BIT_MASK(n) (((n) == 64) ? ~0ULL : ((1ULL << (n)) - 1))
#endif
#define BIT_ULL(nr) (1ULL << (nr))
#define BITS_PER_TYPE(t) (sizeof(t) * 8)
#ifndef hweight8
#define hweight8(x) ((unsigned int)__builtin_popcount((unsigned int)(x) & 0xff))
#define hweight16(x) ((unsigned int)__builtin_popcount((unsigned int)(x) & 0xffff))
#define hweight32(x) ((unsigned int)__builtin_popcount((unsigned int)(x)))
#define hweight64(x) ((unsigned int)__builtin_popcountll((unsigned long long)(x)))
#define hweight_long(x) hweight64(x)
#define __ffs(x) ((unsigned int)__builtin_ctzll((unsigned long long)(x)))
#define __fls(x) (63U - (unsigned int)__builtin_clzll((unsigned long long)(x)))
#ifndef ffs
#define ffs(x) ((unsigned int)__builtin_ffsll((long long)(x)))
#define fls(x) ((x) ? (64U - (unsigned int)__builtin_clzll((unsigned long long)(x))) : 0U)
#endif
#define ffz(x) ffs(~(unsigned long)(x))
#define ilog2(n) ((unsigned int)(63 - __builtin_clzll((unsigned long long)(n))))
#define is_power_of_2(n) ((n) != 0 && (((n) & ((n) - 1)) == 0))
#define roundup_pow_of_two(n) (1UL << (64 - __builtin_clzll((unsigned long long)((n) - 1))))
#define rounddown_pow_of_two(n) (1UL << ilog2(n))
#define order_base_2(n) ilog2((n) - 1)
#endif
#ifndef for_each_set_bit
#define for_each_set_bit(bit, addr, size) for ((bit) = 0; (bit) < (size); (bit)++)
#define for_each_set_bit_from(bit, addr, size) for (; (bit) < (size); (bit)++)
#define for_each_clear_bit(bit, addr, size) for ((bit) = 0; (bit) < (size); (bit)++)
#define for_each_clear_bit_from(bit, addr, size) for (; (bit) < (size); (bit)++)
#define bitmap_zero(dst, n) do { (void)(dst); (void)(n); } while (0)
#define bitmap_fill(dst, n) do { (void)(dst); (void)(n); } while (0)
#define bitmap_set(dst, s, n) do { (void)(dst); (void)(s); (void)(n); } while (0)
#define bitmap_clear(dst, s, n) do { (void)(dst); (void)(s); (void)(n); } while (0)
#define bitmap_weight(src, n) ((unsigned int)(n))
#define bitmap_size(n) ((n) * sizeof(unsigned long))
#define bitmap_zalloc(n, f) cyfw_kzalloc(bitmap_size(n))
#define bitmap_alloc(n, f) cyfw_kzalloc(bitmap_size(n))
#define bitmap_free(p) cyfw_kfree(p)
#define find_first_bit(addr, size) ((unsigned int)(size))
#define find_next_bit(addr, size, off) ((unsigned int)((off) < (size) ? (off) : (size)))
#define find_first_zero_bit(addr, size) ((unsigned int)(size))
#define find_next_zero_bit(addr, size, off) ((unsigned int)((off) < (size) ? (off) : (size)))
#define bitmap_find_next_zero_area(map, size, start, nr, mask) ((unsigned int)(size))
#define bitmap_find_free_region(map, bits, order) (0)
#define bitmap_release_region(map, pos, order) do {} while (0)
#endif

#ifndef check_add_overflow
#define check_add_overflow(a, b, d) (*(d) = (a) + (b), 0)
#define check_sub_overflow(a, b, d) (*(d) = (a) - (b), 0)
#define check_mul_overflow(a, b, d) (*(d) = (a) * (b), 0)
#define check_neg_overflow(a, d) (*(d) = -(a), 0)
#define check_shl_overflow(a, s, d) (*(d) = (a) << (s), 0)
#define u8_add_overflows(a, b) 0
#define u16_add_overflows(a, b) 0
#define u32_add_overflows(a, b) 0
#define u64_add_overflows(a, b) 0
#define size_add(a, b) ((size_t)(a) + (size_t)(b))
#define size_sub(a, b) ((size_t)(a) - (size_t)(b))
#define size_mul(a, b) ((size_t)(a) * (size_t)(b))
#define array_size(a, b) ((size_t)(a) * (size_t)(b))
#define array3_size(a, b, c) ((size_t)(a) * (size_t)(b) * (size_t)(c))
#define struct_size(p, member, count) (sizeof(*(p)) + sizeof((p)->member[0]) * (size_t)(count))
#define struct_size_t(type, member, count) (sizeof(type) + sizeof(((type *)0)->member[0]) * (size_t)(count))
#define flex_array_size(p, member, count) (sizeof((p)->member[0]) * (size_t)(count))
#define min3(a, b, c) min(min((a), (b)), (c))
#define max3(a, b, c) max(max((a), (b)), (c))
#define umin(a, b) min((a), (b))
#define umax(a, b) max((a), (b))
#define clamp_val(v, lo, hi) clamp(v, lo, hi)
#define round_up(x, y) ((((x) + (y) - 1) / (y)) * (y))
#define round_up_t(t, x, y) ((t)round_up((x), (y)))
#define round_down_t(t, x, y) ((t)round_down((x), (y)))
#endif

/* Generic kernel enum/tag declarations recurring in driver headers. */
enum dma_data_direction { CYFW_DMA_DIR_0 = 0 };
enum dma_transfer_direction { CYFW_DMA_XFER_0 = 0 };
enum dma_status { CYFW_DMA_STATUS_0 = 0 };
enum dma_slave_buswidth { CYFW_DMA_BUSWIDTH_0 = 0 };
enum dma_residue_granularity { CYFW_DMA_GRAN_0 = 0 };
enum irqreturn { CYFW_IRQ_RETURN_0 = 0 };
struct platform_device_id { char name[32]; unsigned long driver_data; };
struct resource { unsigned long start; unsigned long end; unsigned long flags; const char *name; };
struct device_node { unsigned long v; };
struct acpi_device { unsigned long v; };
struct device_link { unsigned long v; };
struct class { const char *name; };
struct bus_type { const char *name; };
struct device_type { const char *name; };
struct mfd_cell { const char *name; unsigned long v; };
struct phy { unsigned long v; };
struct regulator { unsigned long v; };
struct pinctrl { unsigned long v; };
struct thermal_zone_device { unsigned long v; };

/* Generic DMA map/unmap and sync stubs. */
#ifndef dma_map_resource
#define dma_map_resource(d, p, s, dir, a) cyfw_dma_map_single((void *)(p), (s))
#define dma_unmap_resource(d, a, s, dir, at) cyfw_dma_unmap_single((a), (s))
#define dma_sync_sg_for_cpu(d, sg, n, dir) do { (void)(sg); (void)(n); } while (0)
#define dma_sync_sg_for_device(d, sg, n, dir) do { (void)(sg); (void)(n); } while (0)
#define dma_sync_single_range_for_cpu(d, a, o, s, dir) do { (void)(a); (void)(o); (void)(s); } while (0)
#define dma_sync_single_range_for_device(d, a, o, s, dir) do { (void)(a); (void)(o); (void)(s); } while (0)
#define dma_sync_sgtable_for_cpu(d, t, dir) do { (void)(t); } while (0)
#define dma_sync_sgtable_for_device(d, t, dir) do { (void)(t); } while (0)
#endif

/* Generic logging no-ops for dev and pr families. */
#define cyfw_log_noop(...) do {} while (0)
#ifndef dev_vdbg
#define dev_vdbg(d, fmt, ...) cyfw_log_noop(d)
#define dev_info(d, fmt, ...) cyfw_log_noop(d)
#define dev_notice(d, fmt, ...) cyfw_log_noop(d)
#define dev_warn(d, fmt, ...) cyfw_log_noop(d)
#define dev_err(d, fmt, ...) cyfw_log_noop(d)
#define dev_dbg_once(d, fmt, ...) cyfw_log_noop(d)
#define dev_info_once(d, fmt, ...) cyfw_log_noop(d)
#define dev_notice_once(d, fmt, ...) cyfw_log_noop(d)
#define dev_warn_once(d, fmt, ...) cyfw_log_noop(d)
#define dev_err_once(d, fmt, ...) cyfw_log_noop(d)
#define dev_dbg_ratelimited(d, fmt, ...) cyfw_log_noop(d)
#define dev_warn_ratelimited(d, fmt, ...) cyfw_log_noop(d)
#define dev_info_ratelimited(d, fmt, ...) cyfw_log_noop(d)
#define dev_err_ratelimited(d, fmt, ...) cyfw_log_noop(d)
#define pr_vdbg(fmt, ...) do {} while (0)
#define pr_debug(fmt, ...) do {} while (0)
#define pr_info(fmt, ...) do {} while (0)
#define pr_notice(fmt, ...) do {} while (0)
#define pr_warn(fmt, ...) do {} while (0)
#define pr_err(fmt, ...) do {} while (0)
#define pr_warn_once(fmt, ...) do {} while (0)
#define pr_info_once(fmt, ...) do {} while (0)
#define pr_err_once(fmt, ...) do {} while (0)
#define print_hex_dump(l, p, r, g, b, buf, len, a) do { (void)(buf); (void)(len); } while (0)
#define dynamic_hex_dump(p, r, g, b, buf, len, a, x, y) do { (void)(buf); (void)(len); } while (0)
#endif

/* Generic spinlock/mutex wrappers. */
#ifndef spin_lock
#define spin_lock(l) do { (void)(l); } while (0)
#define spin_unlock(l) do { (void)(l); } while (0)
#define spin_trylock(l) ((void)(l), 1)
#define spin_lock_nested(l, c) do { (void)(l); (void)(c); } while (0)
#define spin_lock_irq(l) do { (void)(l); } while (0)
#define spin_unlock_irq(l) do { (void)(l); } while (0)
#define raw_spin_lock(l) do { (void)(l); } while (0)
#define raw_spin_unlock(l) do { (void)(l); } while (0)
#define raw_spin_lock_irqsave(l, f) do { (void)(l); (f) = 0; } while (0)
#define raw_spin_unlock_irqrestore(l, f) do { (void)(l); (void)(f); } while (0)
#define spin_lock_init(l) do { (void)(l); } while (0)
#define mutex_lock(l) do { (void)(l); } while (0)
#define mutex_unlock(l) do { (void)(l); } while (0)
#define mutex_lock_interruptible(l) ((void)(l), 0)
#define mutex_trylock(l) ((void)(l), 1)
#define mutex_init(l) do { (void)(l); } while (0)
#define mutex_destroy(l) do { (void)(l); } while (0)
#endif

/* Additional list/ring iterator macros. */
#ifndef list_for_each
#define list_for_each(p, h) for ((p) = NULL; (p) != NULL; )
#define list_for_each_safe(p, n, h) for ((p) = NULL, (n) = NULL; (p) != NULL; )
#define list_for_each_entry_reverse(p, h, m) for ((p) = NULL; (p) != NULL; )
#define list_first_entry_or_null(h, t, m) ((t *)0)
#define list_last_entry(h, t, m) ((t *)0)
#define list_next_entry(p, m) ((typeof(p))0)
#define list_prev_entry(p, m) ((typeof(p))0)
#define list_entry(p, t, m) ((t *)0)
#define list_is_first(p, h) 1
#define list_is_last(p, h) 1
#define list_add(n, h) do { (void)(n); (void)(h); } while (0)
#define list_add_tail(n, h) do { (void)(n); (void)(h); } while (0)
#define list_move(l, h) do { (void)(l); (void)(h); } while (0)
#define list_move_tail(l, h) do { (void)(l); (void)(h); } while (0)
#define list_replace(o, n) do { (void)(o); (void)(n); } while (0)
#define list_splice(i, h) do { (void)(i); (void)(h); } while (0)
#define list_splice_init(i, h) do { (void)(i); (void)(h); } while (0)
#define list_cut_position(l, h, e) do { (void)(l); (void)(h); (void)(e); } while (0)
#define hlist_for_each_entry(p, h, m) for ((p) = NULL; (p) != NULL; )
#define hlist_for_each_entry_safe(p, n, h, m) for ((p) = NULL, (n) = NULL; (p) != NULL; )
#define hlist_add_head(n, h) do { (void)(n); (void)(h); } while (0)
#define hlist_del(n) do { (void)(n); } while (0)
#define hlist_del_init(n) do { (void)(n); } while (0)
#define list_for_each_entry_rcu(p, h, m) for ((p) = NULL; (p) != NULL; )
#define list_for_each_safe_rcu(p, n, h) for ((p) = NULL, (n) = NULL; (p) != NULL; )
#endif

#define kzalloc_obj(...) cyfw_kzalloc(256)
#define kzalloc_objs(...) cyfw_kzalloc(256)
#define kmalloc_obj(...) cyfw_kmalloc(256)
#define kmalloc_objs(...) cyfw_kmalloc(256)


/* cyfw_synth_generated */
struct cyfw_v0 { unsigned long v; };
struct cyfw_v1 { unsigned long v; struct cyfw_v0 f2; };
struct cyfw_v2 { unsigned long v; struct cyfw_v1 f2; 
    unsigned long block_size[64];
};
struct cyfw_v3 { unsigned long v; struct cyfw_v2 f2; 
    struct cyfw_v2 head;
    unsigned long offload_point;
    unsigned long offload_count;
    unsigned long activate;
    unsigned long port_flags;
    unsigned long expires;
    unsigned long bNumEndpoints;
    struct cyfw_v2 desc;
};
struct cyfw_any { struct cyfw_any *self; unsigned long v; };
#define fallthrough do {} while (0)
#define __fallthrough do {} while (0)
#define usb_get_dev(...) 0UL
#define interface_to_usbdev(...) 0UL
#define usb_string(...) 0UL

struct usb_device {
    unsigned long activate;
    unsigned long app_spec;
    unsigned long bEndpointAddress;
    unsigned long bNumEndpoints;
    unsigned long block_size[64];
    unsigned long bus_width;
    unsigned long caps;
    unsigned long card_powered;
    unsigned long card_present;
    unsigned long cmd_mutex;
    struct cyfw_v3 cmnd;
    unsigned long cmnd_out_ep;
    unsigned long cmnd_res_ep;
    unsigned long cmndwork;
    unsigned long command_out_urb;
    unsigned long command_res_urb;
    unsigned long cur_altsetting;
    unsigned long data_inp_ep;
    unsigned long data_out_ep;
    unsigned long deadwork;
    struct cyfw_v3 desc;
    struct cyfw_v3 descriptor;
    unsigned long dev;
    unsigned long dynamic_register_count;
    struct cyfw_v3 endpoint[64];
    unsigned long expires;
    unsigned long f_max;
    unsigned long f_min;
    unsigned long fbs[64];
    struct cyfw_v3 fn[64];
    unsigned long hc_info;
    struct cyfw_v3 head;
    unsigned long iManufacturer;
    unsigned long iProduct;
    unsigned long iSerialNumber;
    unsigned long idProduct;
    unsigned long idVendor;
    struct cyfw_v3 inactivity_timer;
    unsigned long interface;
    unsigned long irq_disabled;
    unsigned long irq_enabled;
    unsigned long irq_mutex;
    unsigned long irqs_queued;
    unsigned long kref;
    unsigned long large_usb_packets;
    unsigned long max_blk_count;
    unsigned long max_blk_size;
    unsigned long max_req_size;
    unsigned long max_seg_size;
    unsigned long max_segs;
    unsigned long mmc;
    unsigned long ocr_avail;
    unsigned long offload_count;
    unsigned long offload_point;
    unsigned long ops;
    unsigned long pollwork;
    unsigned long port_flags;
    unsigned long read_only;
    struct cyfw_v3 sdio_register[64];
    unsigned long sg_transfer_timer;
    struct cyfw_v3 system_port_status;
    unsigned long total_offload_count;
    struct cyfw_any * udev;
    unsigned long usb_timed_out;
    unsigned long wMaxPacketSize;
};
#define usb_alloc_urb(...) 0UL
#define devm_mmc_alloc_host(...) 0UL

struct vub300_mmc_host {
    unsigned long activate;
    unsigned long app_spec;
    unsigned long bEndpointAddress;
    unsigned long bNumEndpoints;
    unsigned long block_size[64];
    unsigned long bus_width;
    unsigned long caps;
    unsigned long card_powered;
    unsigned long card_present;
    unsigned long cmd_mutex;
    struct cyfw_v3 cmnd;
    unsigned long cmnd_out_ep;
    unsigned long cmnd_res_ep;
    unsigned long cmndwork;
    unsigned long command_out_urb;
    unsigned long command_res_urb;
    unsigned long cur_altsetting;
    unsigned long data_inp_ep;
    unsigned long data_out_ep;
    unsigned long deadwork;
    struct cyfw_v3 desc;
    struct cyfw_v3 descriptor;
    unsigned long dev;
    unsigned long dynamic_register_count;
    struct cyfw_v3 endpoint[64];
    unsigned long expires;
    unsigned long f_max;
    unsigned long f_min;
    unsigned long fbs[64];
    struct cyfw_v3 fn[64];
    unsigned long hc_info;
    struct cyfw_v3 head;
    unsigned long iManufacturer;
    unsigned long iProduct;
    unsigned long iSerialNumber;
    unsigned long idProduct;
    unsigned long idVendor;
    struct cyfw_v3 inactivity_timer;
    unsigned long interface;
    unsigned long irq_disabled;
    unsigned long irq_enabled;
    unsigned long irq_mutex;
    unsigned long irqs_queued;
    unsigned long kref;
    unsigned long large_usb_packets;
    unsigned long max_blk_count;
    unsigned long max_blk_size;
    unsigned long max_req_size;
    unsigned long max_seg_size;
    unsigned long max_segs;
    unsigned long mmc;
    unsigned long ocr_avail;
    unsigned long offload_count;
    unsigned long offload_point;
    unsigned long ops;
    unsigned long pollwork;
    unsigned long port_flags;
    unsigned long read_only;
    struct cyfw_v3 sdio_register[64];
    unsigned long sg_transfer_timer;
    struct cyfw_v3 system_port_status;
    unsigned long total_offload_count;
    struct cyfw_any * udev;
    unsigned long usb_timed_out;
    unsigned long wMaxPacketSize;
};

struct mmc_host {
    unsigned long activate;
    unsigned long app_spec;
    unsigned long bEndpointAddress;
    unsigned long bNumEndpoints;
    unsigned long block_size[64];
    unsigned long bus_width;
    unsigned long caps;
    unsigned long card_powered;
    unsigned long card_present;
    unsigned long cmd_mutex;
    struct cyfw_v3 cmnd;
    unsigned long cmnd_out_ep;
    unsigned long cmnd_res_ep;
    unsigned long cmndwork;
    unsigned long command_out_urb;
    unsigned long command_res_urb;
    unsigned long cur_altsetting;
    unsigned long data_inp_ep;
    unsigned long data_out_ep;
    unsigned long deadwork;
    struct cyfw_v3 desc;
    struct cyfw_v3 descriptor;
    unsigned long dev;
    unsigned long dynamic_register_count;
    struct cyfw_v3 endpoint[64];
    unsigned long expires;
    unsigned long f_max;
    unsigned long f_min;
    unsigned long fbs[64];
    struct cyfw_v3 fn[64];
    unsigned long hc_info;
    struct cyfw_v3 head;
    unsigned long iManufacturer;
    unsigned long iProduct;
    unsigned long iSerialNumber;
    unsigned long idProduct;
    unsigned long idVendor;
    struct cyfw_v3 inactivity_timer;
    unsigned long interface;
    unsigned long irq_disabled;
    unsigned long irq_enabled;
    unsigned long irq_mutex;
    unsigned long irqs_queued;
    unsigned long kref;
    unsigned long large_usb_packets;
    unsigned long max_blk_count;
    unsigned long max_blk_size;
    unsigned long max_req_size;
    unsigned long max_seg_size;
    unsigned long max_segs;
    unsigned long mmc;
    unsigned long ocr_avail;
    unsigned long offload_count;
    unsigned long offload_point;
    unsigned long ops;
    unsigned long pollwork;
    unsigned long port_flags;
    unsigned long read_only;
    struct cyfw_v3 sdio_register[64];
    unsigned long sg_transfer_timer;
    struct cyfw_v3 system_port_status;
    unsigned long total_offload_count;
    struct cyfw_any * udev;
    unsigned long usb_timed_out;
    unsigned long wMaxPacketSize;
};
static unsigned long force_1_bit_data_xfers = 0;
#define MMC_CAP_4_BIT_DATA 0UL
static unsigned long force_polling_for_irqs = 0;
#define MMC_CAP_SDIO_IRQ 0UL
#define MMC_CAP_NEEDS_POLL 0UL
static unsigned long limit_speed_to_24_MHz = 0;
#define MMC_CAP_MMC_HIGHSPEED 0UL
#define MMC_CAP_SD_HIGHSPEED 0UL
static unsigned long force_max_req_size = 0;
#define MMC_VDD_165_195 0UL
#define MMC_VDD_20_21 0UL
#define MMC_VDD_21_22 0UL
#define MMC_VDD_22_23 0UL
#define MMC_VDD_23_24 0UL
#define MMC_VDD_24_25 0UL
#define MMC_VDD_25_26 0UL
#define MMC_VDD_26_27 0UL
#define MMC_VDD_27_28 0UL
#define MMC_VDD_28_29 0UL
#define MMC_VDD_29_30 0UL
#define MMC_VDD_30_31 0UL
#define MMC_VDD_31_32 0UL
#define MMC_VDD_32_33 0UL
#define MMC_VDD_33_34 0UL
#define MMC_VDD_34_35 0UL
#define MMC_VDD_35_36 0UL
static unsigned long vub300_mmc_ops = 0;
#define mmc_priv(...) 0UL

struct usb_interface {
    unsigned long activate;
    unsigned long app_spec;
    unsigned long bEndpointAddress;
    unsigned long bNumEndpoints;
    unsigned long block_size[64];
    unsigned long bus_width;
    unsigned long caps;
    unsigned long card_powered;
    unsigned long card_present;
    unsigned long cmd_mutex;
    struct cyfw_v3 cmnd;
    unsigned long cmnd_out_ep;
    unsigned long cmnd_res_ep;
    unsigned long cmndwork;
    unsigned long command_out_urb;
    unsigned long command_res_urb;
    unsigned long cur_altsetting;
    unsigned long data_inp_ep;
    unsigned long data_out_ep;
    unsigned long deadwork;
    struct cyfw_v3 desc;
    struct cyfw_v3 descriptor;
    unsigned long dev;
    unsigned long dynamic_register_count;
    struct cyfw_v3 endpoint[64];
    unsigned long expires;
    unsigned long f_max;
    unsigned long f_min;
    unsigned long fbs[64];
    struct cyfw_v3 fn[64];
    unsigned long hc_info;
    struct cyfw_v3 head;
    unsigned long iManufacturer;
    unsigned long iProduct;
    unsigned long iSerialNumber;
    unsigned long idProduct;
    unsigned long idVendor;
    struct cyfw_v3 inactivity_timer;
    unsigned long interface;
    unsigned long irq_disabled;
    unsigned long irq_enabled;
    unsigned long irq_mutex;
    unsigned long irqs_queued;
    unsigned long kref;
    unsigned long large_usb_packets;
    unsigned long max_blk_count;
    unsigned long max_blk_size;
    unsigned long max_req_size;
    unsigned long max_seg_size;
    unsigned long max_segs;
    unsigned long mmc;
    unsigned long ocr_avail;
    unsigned long offload_count;
    unsigned long offload_point;
    unsigned long ops;
    unsigned long pollwork;
    unsigned long port_flags;
    unsigned long read_only;
    struct cyfw_v3 sdio_register[64];
    unsigned long sg_transfer_timer;
    struct cyfw_v3 system_port_status;
    unsigned long total_offload_count;
    struct cyfw_any * udev;
    unsigned long usb_timed_out;
    unsigned long wMaxPacketSize;
};

struct usb_host_interface {
    unsigned long activate;
    unsigned long app_spec;
    unsigned long bEndpointAddress;
    unsigned long bNumEndpoints;
    unsigned long block_size[64];
    unsigned long bus_width;
    unsigned long caps;
    unsigned long card_powered;
    unsigned long card_present;
    unsigned long cmd_mutex;
    struct cyfw_v3 cmnd;
    unsigned long cmnd_out_ep;
    unsigned long cmnd_res_ep;
    unsigned long cmndwork;
    unsigned long command_out_urb;
    unsigned long command_res_urb;
    unsigned long cur_altsetting;
    unsigned long data_inp_ep;
    unsigned long data_out_ep;
    unsigned long deadwork;
    struct cyfw_v3 desc;
    struct cyfw_v3 descriptor;
    unsigned long dev;
    unsigned long dynamic_register_count;
    struct cyfw_v3 endpoint[64];
    unsigned long expires;
    unsigned long f_max;
    unsigned long f_min;
    unsigned long fbs[64];
    struct cyfw_v3 fn[64];
    unsigned long hc_info;
    struct cyfw_v3 head;
    unsigned long iManufacturer;
    unsigned long iProduct;
    unsigned long iSerialNumber;
    unsigned long idProduct;
    unsigned long idVendor;
    struct cyfw_v3 inactivity_timer;
    unsigned long interface;
    unsigned long irq_disabled;
    unsigned long irq_enabled;
    unsigned long irq_mutex;
    unsigned long irqs_queued;
    unsigned long kref;
    unsigned long large_usb_packets;
    unsigned long max_blk_count;
    unsigned long max_blk_size;
    unsigned long max_req_size;
    unsigned long max_seg_size;
    unsigned long max_segs;
    unsigned long mmc;
    unsigned long ocr_avail;
    unsigned long offload_count;
    unsigned long offload_point;
    unsigned long ops;
    unsigned long pollwork;
    unsigned long port_flags;
    unsigned long read_only;
    struct cyfw_v3 sdio_register[64];
    unsigned long sg_transfer_timer;
    struct cyfw_v3 system_port_status;
    unsigned long total_offload_count;
    struct cyfw_any * udev;
    unsigned long usb_timed_out;
    unsigned long wMaxPacketSize;
};

struct usb_endpoint_descriptor {
    unsigned long activate;
    unsigned long app_spec;
    unsigned long bEndpointAddress;
    unsigned long bNumEndpoints;
    unsigned long block_size[64];
    unsigned long bus_width;
    unsigned long caps;
    unsigned long card_powered;
    unsigned long card_present;
    unsigned long cmd_mutex;
    struct cyfw_v3 cmnd;
    unsigned long cmnd_out_ep;
    unsigned long cmnd_res_ep;
    unsigned long cmndwork;
    unsigned long command_out_urb;
    unsigned long command_res_urb;
    unsigned long cur_altsetting;
    unsigned long data_inp_ep;
    unsigned long data_out_ep;
    unsigned long deadwork;
    struct cyfw_v3 desc;
    struct cyfw_v3 descriptor;
    unsigned long dev;
    unsigned long dynamic_register_count;
    struct cyfw_v3 endpoint[64];
    unsigned long expires;
    unsigned long f_max;
    unsigned long f_min;
    unsigned long fbs[64];
    struct cyfw_v3 fn[64];
    unsigned long hc_info;
    struct cyfw_v3 head;
    unsigned long iManufacturer;
    unsigned long iProduct;
    unsigned long iSerialNumber;
    unsigned long idProduct;
    unsigned long idVendor;
    struct cyfw_v3 inactivity_timer;
    unsigned long interface;
    unsigned long irq_disabled;
    unsigned long irq_enabled;
    unsigned long irq_mutex;
    unsigned long irqs_queued;
    unsigned long kref;
    unsigned long large_usb_packets;
    unsigned long max_blk_count;
    unsigned long max_blk_size;
    unsigned long max_req_size;
    unsigned long max_seg_size;
    unsigned long max_segs;
    unsigned long mmc;
    unsigned long ocr_avail;
    unsigned long offload_count;
    unsigned long offload_point;
    unsigned long ops;
    unsigned long pollwork;
    unsigned long port_flags;
    unsigned long read_only;
    struct cyfw_v3 sdio_register[64];
    unsigned long sg_transfer_timer;
    struct cyfw_v3 system_port_status;
    unsigned long total_offload_count;
    struct cyfw_any * udev;
    unsigned long usb_timed_out;
    unsigned long wMaxPacketSize;
};
#define usb_endpoint_is_bulk_in(...) 0UL
#define usb_endpoint_is_bulk_out(...) 0UL
#define usb_control_msg(...) 0UL
#define usb_rcvctrlpipe(...) 0UL
#define GET_HC_INF0 0UL
#define USB_DIR_IN 0UL
#define USB_TYPE_VENDOR 0UL
#define USB_RECIP_DEVICE 0UL
#define usb_sndctrlpipe(...) 0UL
#define SET_ROM_WAIT_STATES 0UL
#define USB_DIR_OUT 0UL
static unsigned long firmware_rom_wait_states = 0;
#define GET_SYSTEM_PORT_STATUS 0UL
#define usb_set_intfdata(...) 0UL
#define INIT_DELAYED_WORK(...) 0UL
static unsigned long vub300_pollwork_thread = 0;
#define INIT_WORK(...) 0UL
static unsigned long vub300_cmndwork_thread = 0;
static unsigned long vub300_deadwork_thread = 0;
#define kref_init(...) 0UL
#define timer_setup(...) 0UL
static unsigned long vub300_sg_timed_out = 0;
#define kref_get(...) 0UL
static unsigned long vub300_inactivity_timer_expired = 0;
#define add_timer(...) 0UL
#define mmc_add_host(...) 0UL
#define timer_delete_sync(...) 0UL
#define usb_free_urb(...) 0UL
#define usb_put_dev(...) 0UL

#endif /* CY_FW_LINUX_KERNEL_SHIM_H */
