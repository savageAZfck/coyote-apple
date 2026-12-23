/* generated cy-fw slice fuzz harness */
#ifndef CYFW_SLICE_SHIM
#define CYFW_SLICE_SHIM "/Users/adamclark/coyote-apple/cy_fw/shims/slices/nvme_01_26acdaa357/nvme_init_ctrl_shim.h"
#endif
#include CYFW_SLICE_SHIM
static unsigned char cyfw_safe_area[1048576] __attribute__((aligned(16)));
static unsigned char cyfw_scratch_area[1048576] __attribute__((aligned(16)));
#ifdef apple_nvme_from_queue
#undef apple_nvme_from_queue
#define apple_nvme_from_queue(...) ((void*)cyfw_safe_area)
#endif
#ifdef bus_to_hcd
#undef bus_to_hcd
#define bus_to_hcd(...) ((void*)cyfw_safe_area)
#endif
#ifdef cqhci_pltfm_init
#undef cqhci_pltfm_init
#define cqhci_pltfm_init(...) ((void*)cyfw_safe_area)
#endif
#ifdef dev_get_drvdata
#undef dev_get_drvdata
#define dev_get_drvdata(...) ((void*)cyfw_safe_area)
#endif
#ifdef dev_get_platdata
#undef dev_get_platdata
#define dev_get_platdata(...) ((void*)cyfw_safe_area)
#endif
#ifdef devres_alloc
#undef devres_alloc
#define devres_alloc(...) ((void*)cyfw_safe_area)
#endif
#ifdef hcd_to_bus
#undef hcd_to_bus
#define hcd_to_bus(...) ((void*)cyfw_safe_area)
#endif
#ifdef hcd_to_ehci
#undef hcd_to_ehci
#define hcd_to_ehci(...) ((void*)cyfw_safe_area)
#endif
#ifdef hcd_to_ehci_priv
#undef hcd_to_ehci_priv
#define hcd_to_ehci_priv(...) ((void*)cyfw_safe_area)
#endif
#ifdef hcd_to_max3421
#undef hcd_to_max3421
#define hcd_to_max3421(...) ((void*)cyfw_safe_area)
#endif
#ifdef hcd_to_xhci
#undef hcd_to_xhci
#define hcd_to_xhci(...) ((void*)cyfw_safe_area)
#endif
#ifdef i2c_get_adapdata
#undef i2c_get_adapdata
#define i2c_get_adapdata(...) ((void*)cyfw_safe_area)
#endif
#ifdef mmc_cqe_priv
#undef mmc_cqe_priv
#define mmc_cqe_priv(...) ((void*)cyfw_safe_area)
#endif
#ifdef mmc_dev
#undef mmc_dev
#define mmc_dev(...) ((void*)cyfw_safe_area)
#endif
#ifdef mmc_get_drvdata
#undef mmc_get_drvdata
#define mmc_get_drvdata(...) ((void*)cyfw_safe_area)
#endif
#ifdef mmc_priv
#undef mmc_priv
#define mmc_priv(...) ((void*)cyfw_safe_area)
#endif
#ifdef nvme_get_ctrl
#undef nvme_get_ctrl
#define nvme_get_ctrl(...) ((void*)cyfw_safe_area)
#endif
#ifdef of_find_device_by_node
#undef of_find_device_by_node
#define of_find_device_by_node(...) ((void*)cyfw_safe_area)
#endif
#ifdef pci_get_drvdata
#undef pci_get_drvdata
#define pci_get_drvdata(...) ((void*)cyfw_safe_area)
#endif
#ifdef platform_get_drvdata
#undef platform_get_drvdata
#define platform_get_drvdata(...) ((void*)cyfw_safe_area)
#endif
#ifdef platform_get_platform_data
#undef platform_get_platform_data
#define platform_get_platform_data(...) ((void*)cyfw_safe_area)
#endif
#ifdef platform_get_resource
#undef platform_get_resource
#define platform_get_resource(...) ((void*)cyfw_safe_area)
#endif
#ifdef queue_to_apple_nvme
#undef queue_to_apple_nvme
#define queue_to_apple_nvme(...) ((void*)cyfw_safe_area)
#endif
#ifdef sdhci_pltfm_priv
#undef sdhci_pltfm_priv
#define sdhci_pltfm_priv(...) ((void*)cyfw_safe_area)
#endif
#ifdef sdhci_priv
#undef sdhci_priv
#define sdhci_priv(...) ((void*)cyfw_safe_area)
#endif
#ifdef sdhci_priv_msm_offset
#undef sdhci_priv_msm_offset
#define sdhci_priv_msm_offset(...) ((void*)cyfw_safe_area)
#endif
#ifdef spi_controller_get_devdata
#undef spi_controller_get_devdata
#define spi_controller_get_devdata(...) ((void*)cyfw_safe_area)
#endif
#ifdef to_virtio_mmio_device
#undef to_virtio_mmio_device
#define to_virtio_mmio_device(...) ((void*)cyfw_safe_area)
#endif
#undef memset
static void *cyfw_fuzz_memset(void *p, int v, size_t n) { if (n > 65536) n = 65536; return __builtin_memset(p, v, n); }
#define memset(p, v, n) cyfw_fuzz_memset((p), (v), (n))
#undef FIELD_PREP
#define FIELD_PREP(mask, val) ((mask) ? (((val) << __builtin_ctzll(mask)) & (mask)) : 0)
#undef FIELD_GET
#define FIELD_GET(mask, reg) ((mask) ? (((reg) & (mask)) >> __builtin_ctzll(mask)) : 0)
static const unsigned char cyfw_steer_lines[8192] = {  };
struct cyfw_fault_state cyfw_faults;
u8 cyfw_angelic_readb(const volatile void *, int);
u16 cyfw_angelic_readw(const volatile void *, int);
u32 cyfw_angelic_readl(const volatile void *, int);
u64 cyfw_angelic_readq(const volatile void *, int);
#undef request_irq
#undef request_threaded_irq
#undef devm_request_irq
#undef devm_request_threaded_irq
#define request_irq(irq, h, f, n, d) (cyfw_faults.irq_dropped ? -1 : 0)
#define request_threaded_irq(irq, h, t, f, n, d) (cyfw_faults.irq_dropped ? -1 : 0)
#define devm_request_irq(d, irq, h, f, n, c) (cyfw_faults.irq_dropped ? -1 : 0)
#define devm_request_threaded_irq(d, irq, h, t, f, n, c) (cyfw_faults.irq_dropped ? -1 : 0)
#undef readb
#define readb(a) cyfw_angelic_readb((const volatile void *)(a), __LINE__)
#undef readw
#define readw(a) cyfw_angelic_readw((const volatile void *)(a), __LINE__)
#undef readl
#define readl(a) cyfw_angelic_readl((const volatile void *)(a), __LINE__)
#undef readq
#define readq(a) cyfw_angelic_readq((const volatile void *)(a), __LINE__)
#ifndef CYFW_SLICE_FILE
#define CYFW_SLICE_FILE "/Users/adamclark/coyote-apple/cy_fw/slices/nvme_01_26acdaa357/nvme_init_ctrl.c"
#endif
#include CYFW_SLICE_FILE

static const int64_t cyfw_scalar_edges[] = {0, 1, 2, 3, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 255, 256, 511, 512, 1023, 1024, 4095, 4096, 65535, 65536, 2147483647, 0xffffffffULL, 0xffffffffffffffffULL};
static long long cyfw_parse_ll(const char *s) { long long v = 0; while (*s >= 48 && *s <= 57) { v = v * 10 + (*s - 48); s++; } return v; }
static uint64_t cyfw_rng_state = 0x9e3779b97f4a7c15ULL;
static unsigned cyfw_alloc_step = 0;
static unsigned char cyfw_pool[1u << 20];
static size_t cyfw_pool_off = 0;
static uint64_t cyfw_rnd(void) { uint64_t x = cyfw_rng_state; x ^= x << 13; x ^= x >> 7; x ^= x << 17; cyfw_rng_state = x; return x; }
static void *cyfw_pool_alloc(size_t n, int zero) { if (n > 4096) n = 4096; if (cyfw_pool_off + n + 16 > sizeof(cyfw_pool)) cyfw_pool_off = 0; unsigned char *p = cyfw_pool + cyfw_pool_off; cyfw_pool_off += (n + 15) & ~(size_t)15; if (zero) memset(p, 0, n); return p; }
static unsigned char cyfw_lazy_pool[1u << 22]; static size_t cyfw_lazy_off = 0; static unsigned cyfw_lazy_n = 0;
static void cyfw_lazy_reset(void) { cyfw_lazy_off = 0; cyfw_lazy_n = 0; }
static void *cyfw_lazy_alloc(size_t n) { if (n < 16) n = 16; n = (n + 15) & ~(size_t)15; if (cyfw_lazy_n >= 256 || cyfw_lazy_off + n > sizeof(cyfw_lazy_pool)) cyfw_lazy_reset(); unsigned char *p = cyfw_lazy_pool + cyfw_lazy_off; cyfw_lazy_off += n; cyfw_lazy_n++; memset(p, 0, n); return p; }
void *cyfw_kmalloc(size_t n) { cyfw_alloc_step++; if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL; return cyfw_pool_alloc(n, 0); }
void *cyfw_kzalloc(size_t n) { cyfw_alloc_step++; if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL; return cyfw_pool_alloc(n, 1); }
void cyfw_kfree(const void *p) { (void)p; }
static uintptr_t cyfw_dma_active[1024]; static size_t cyfw_dma_active_n = 0;
static void cyfw_dma_fail(const char *why) { extern long write(int, const void*, unsigned long); write(2, "CYFW_INVARIANT:", 15); for (const char *p = why; *p; p++) write(2, p, 1); write(2, "!", 1); __builtin_trap(); }
static void cyfw_dma_record(uintptr_t a) { for (size_t i = 0; i < cyfw_dma_active_n; i++) if (cyfw_dma_active[i] == a) cyfw_dma_fail("double_map"); if (cyfw_dma_active_n < 1024) cyfw_dma_active[cyfw_dma_active_n++] = a; }
static void cyfw_dma_release(uintptr_t a) { for (size_t i = 0; i < cyfw_dma_active_n; i++) if (cyfw_dma_active[i] == a) { cyfw_dma_active[i] = cyfw_dma_active[--cyfw_dma_active_n]; return; } cyfw_dma_fail("double_unmap"); }
void *cyfw_dma_alloc_coherent(size_t n, dma_addr_t *h) { void *p = cyfw_kzalloc(n); if (h) *h = (dma_addr_t)(uintptr_t)p; return p; }
void cyfw_dma_free_coherent(void *v, size_t n, dma_addr_t h) { (void)n; (void)h; cyfw_kfree(v); }
dma_addr_t cyfw_dma_map_single(void *p, size_t s) { uintptr_t a = ((uintptr_t)p ^ (uintptr_t)s) | 0x1000ULL; if (cyfw_faults.dma_reorder && cyfw_dma_active_n > 0) { return (dma_addr_t)cyfw_dma_active[cyfw_rnd() % cyfw_dma_active_n]; } cyfw_dma_record(a); return (dma_addr_t)a; }
void cyfw_dma_unmap_single(dma_addr_t a, size_t s) { (void)s; if (cyfw_faults.dma_reorder && cyfw_dma_active_n > 1) { cyfw_dma_release(cyfw_dma_active[0]); return; } cyfw_dma_release((uintptr_t)a); }
dma_addr_t cyfw_dma_map_page(size_t s) { return 0x1000ULL + (dma_addr_t)s; }
int cyfw_dma_map_sg(int n) { return n; }
void cyfw_dma_unmap_sg(int n) { (void)n; }
static const uint64_t cyfw_mmio_table[8] = {0, 1, 3, 0xffffffffULL, 0x80000000ULL, 0xffffULL, 0x100ULL, 0x5a5a5a5aULL};
static uint64_t cyfw_mmio_val(const volatile void *addr) { uintptr_t a = (uintptr_t)addr; uint64_t e = cyfw_faults.mmio_epoch++; uint64_t v = cyfw_mmio_table[(unsigned)((a ^ (e * 2654435761ULL) ^ cyfw_rnd()) & 7)]; if (cyfw_faults.mmio_stuck) v = 0x5a5a5a5aULL; if (cyfw_faults.mmio_torn) v ^= (v << 17) ^ (a & 0xff); return v; }
static uint64_t cyfw_angelic_bind(const volatile void *a, int line) { if (line >= 0 && line < 8192 && cyfw_steer_lines[line]) { cyfw_faults.mmio_epoch++; return 0ULL; } return cyfw_mmio_val(a); }
u8 cyfw_angelic_readb(const volatile void *a, int line) { return (u8)cyfw_angelic_bind(a, line); }
u16 cyfw_angelic_readw(const volatile void *a, int line) { return (u16)cyfw_angelic_bind(a, line); }
u32 cyfw_angelic_readl(const volatile void *a, int line) { return (u32)cyfw_angelic_bind(a, line); }
u64 cyfw_angelic_readq(const volatile void *a, int line) { return cyfw_angelic_bind(a, line); }
u8 cyfw_readb(const volatile void *a) { return (u8)cyfw_angelic_bind(a, 0); }
u16 cyfw_readw(const volatile void *a) { return (u16)cyfw_angelic_bind(a, 0); }
u32 cyfw_readl(const volatile void *a) { return (u32)cyfw_angelic_bind(a, 0); }
u64 cyfw_readq(const volatile void *a) { return cyfw_angelic_bind(a, 0); }
void cyfw_writeb(u8 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }
void cyfw_writew(u16 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }
void cyfw_writel(u32 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }
void cyfw_writeq(u64 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }
static void cyfw_init_cyfw_any(struct cyfw_any *p, int depth);
static void cyfw_init_cyfw_v0(struct cyfw_v0 *p, int depth);
static void cyfw_init_cyfw_v1(struct cyfw_v1 *p, int depth);
static void cyfw_init_cyfw_v2(struct cyfw_v2 *p, int depth);
static void cyfw_init_cyfw_v3(struct cyfw_v3 *p, int depth);
static void cyfw_init_device(struct device *p, int depth);
static void cyfw_init_nvme_ctrl(struct nvme_ctrl *p, int depth);
static void cyfw_init_nvme_ctrl_ops(struct nvme_ctrl_ops *p, int depth);
static void cyfw_init_cyfw_any(struct cyfw_any *p, int depth) {
  if (!p) return;
  memset(p, 0, sizeof(*p));
  uint64_t cyfw_qs = 16;
  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};
  { void *cyfw_lz = cyfw_lazy_alloc(sizeof(struct cyfw_any) + 64); p->self = (typeof(p->self))(struct cyfw_any*)cyfw_lz; if (depth > 0 && cyfw_lz) cyfw_init_cyfw_any((struct cyfw_any*)cyfw_lz, depth - 1); else if (cyfw_lz) { for (size_t cyfw_j = 0; cyfw_j < 8; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; } }
  p->v = (typeof(p->v))1;
  p->devt = (typeof(p->devt))1;
  p->class = (typeof(p->class))1;
  p->parent = (typeof(p->parent))1;
  p->groups = (typeof(p->groups))1;
  p->release = (typeof(p->release))1;
  p->driver_data = (typeof(p->driver_data))1;
}
static void cyfw_init_cyfw_v0(struct cyfw_v0 *p, int depth) {
  if (!p) return;
  memset(p, 0, sizeof(*p));
  uint64_t cyfw_qs = 16;
  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};
  p->v = (typeof(p->v))1;
}
static void cyfw_init_cyfw_v1(struct cyfw_v1 *p, int depth) {
  if (!p) return;
  memset(p, 0, sizeof(*p));
  uint64_t cyfw_qs = 16;
  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};
  p->v = (typeof(p->v))1;
  cyfw_init_cyfw_v0(&p->f2, depth > 0 ? depth - 1 : 0);
}
static void cyfw_init_cyfw_v2(struct cyfw_v2 *p, int depth) {
  if (!p) return;
  memset(p, 0, sizeof(*p));
  uint64_t cyfw_qs = 16;
  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};
  p->v = (typeof(p->v))1;
  cyfw_init_cyfw_v1(&p->f2, depth > 0 ? depth - 1 : 0);
  p->opcode = (typeof(p->opcode))1;
}
static void cyfw_init_cyfw_v3(struct cyfw_v3 *p, int depth) {
  if (!p) return;
  memset(p, 0, sizeof(*p));
  uint64_t cyfw_qs = 16;
  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};
  p->v = (typeof(p->v))1;
  cyfw_init_cyfw_v2(&p->f2, depth > 0 ? depth - 1 : 0);
  cyfw_init_cyfw_v2(&p->common, depth > 0 ? depth - 1 : 0);
}
static void cyfw_init_device(struct device *p, int depth) {
  if (!p) return;
  memset(p, 0, sizeof(*p));
  uint64_t cyfw_qs = 16;
  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};
  { void *cyfw_lz = cyfw_lazy_alloc(512); if (cyfw_lz) { for (size_t cyfw_j = 0; cyfw_j < 64; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; } p->parent = (typeof(p->parent))cyfw_lz; }
  { void *cyfw_lz = cyfw_lazy_alloc(512); if (cyfw_lz) { for (size_t cyfw_j = 0; cyfw_j < 64; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; } p->init_name = (typeof(p->init_name))cyfw_lz; }
  { void *cyfw_lz = cyfw_lazy_alloc(512); if (cyfw_lz) { for (size_t cyfw_j = 0; cyfw_j < 64; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; } p->driver_data = (typeof(p->driver_data))cyfw_lz; }
  { void *cyfw_lz = cyfw_lazy_alloc(512); if (cyfw_lz) { for (size_t cyfw_j = 0; cyfw_j < 64; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; } p->dma_mask = (typeof(p->dma_mask))cyfw_lz; }
  p->coherent_dma_mask = (typeof(p->coherent_dma_mask))(uintptr_t)cyfw_scratch_area;
  p->id = (typeof(p->id))1;
  { void *cyfw_lz = cyfw_lazy_alloc(512); if (cyfw_lz) { for (size_t cyfw_j = 0; cyfw_j < 64; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; } p->of_node = (typeof(p->of_node))cyfw_lz; }
}
static void cyfw_init_nvme_ctrl(struct nvme_ctrl *p, int depth) {
  if (!p) return;
  memset(p, 0, sizeof(*p));
  uint64_t cyfw_qs = 16;
  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};
  p->admin_timeout = (typeof(p->admin_timeout))1;
  p->async_event_work = (typeof(p->async_event_work))1;
  p->cels = (typeof(p->cels))1;
  p->class = (typeof(p->class))1;
  cyfw_init_cyfw_v3(&p->common, depth > 0 ? depth - 1 : 0);
  p->ctrl_device = (typeof(p->ctrl_device))1;
  p->delete_work = (typeof(p->delete_work))1;
  p->dev = (typeof(p->dev))1;
  p->dev_attr_groups = (typeof(p->dev_attr_groups))1;
  { void *cyfw_lz = cyfw_lazy_alloc(sizeof(struct cyfw_any) + 64); p->device = (typeof(p->device))(struct cyfw_any*)cyfw_lz; if (depth > 0 && cyfw_lz) cyfw_init_cyfw_any((struct cyfw_any*)cyfw_lz, depth - 1); else if (cyfw_lz) { for (size_t cyfw_j = 0; cyfw_j < 8; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; } }
  p->devt = (typeof(p->devt))1;
  p->discard_page = (typeof(p->discard_page))1;
  p->failfast_work = (typeof(p->failfast_work))1;
  p->flags = (typeof(p->flags))1;
  p->fw_act_work = (typeof(p->fw_act_work))1;
  p->groups = (typeof(p->groups))1;
  p->instance = (typeof(p->instance))1;
  p->io_timeout = (typeof(p->io_timeout))1;
  cyfw_init_cyfw_v3(&p->ka_cmd, depth > 0 ? depth - 1 : 0);
  p->ka_last_check_time = (typeof(p->ka_last_check_time))1;
  p->ka_work = (typeof(p->ka_work))1;
  p->lock = (typeof(p->lock))1;
  p->namespaces = (typeof(p->namespaces))1;
  p->namespaces_lock = (typeof(p->namespaces_lock))1;
  p->numa_node = (typeof(p->numa_node))1;
  p->opcode = (typeof(p->opcode))1;
  p->ops = (typeof(p->ops))1;
  p->parent = (typeof(p->parent))1;
  p->passthru_err_log_enabled = (typeof(p->passthru_err_log_enabled))1;
  p->quirks = (typeof(p->quirks))1;
  p->release = (typeof(p->release))1;
  p->scan_lock = (typeof(p->scan_lock))1;
  p->scan_work = (typeof(p->scan_work))1;
  p->srcu = (typeof(p->srcu))1;
  p->state = (typeof(p->state))1;
  p->state_wq = (typeof(p->state_wq))1;
}
static void cyfw_init_nvme_ctrl_ops(struct nvme_ctrl_ops *p, int depth) {
  if (!p) return;
  memset(p, 0, sizeof(*p));
  uint64_t cyfw_qs = 16;
  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};
  p->admin_timeout = (typeof(p->admin_timeout))1;
  p->async_event_work = (typeof(p->async_event_work))1;
  p->cels = (typeof(p->cels))1;
  p->class = (typeof(p->class))1;
  cyfw_init_cyfw_v3(&p->common, depth > 0 ? depth - 1 : 0);
  p->ctrl_device = (typeof(p->ctrl_device))1;
  p->delete_work = (typeof(p->delete_work))1;
  p->dev = (typeof(p->dev))1;
  p->dev_attr_groups = (typeof(p->dev_attr_groups))1;
  { void *cyfw_lz = cyfw_lazy_alloc(sizeof(struct cyfw_any) + 64); p->device = (typeof(p->device))(struct cyfw_any*)cyfw_lz; if (depth > 0 && cyfw_lz) cyfw_init_cyfw_any((struct cyfw_any*)cyfw_lz, depth - 1); else if (cyfw_lz) { for (size_t cyfw_j = 0; cyfw_j < 8; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; } }
  p->devt = (typeof(p->devt))1;
  p->discard_page = (typeof(p->discard_page))1;
  p->failfast_work = (typeof(p->failfast_work))1;
  p->flags = (typeof(p->flags))1;
  p->fw_act_work = (typeof(p->fw_act_work))1;
  p->groups = (typeof(p->groups))1;
  p->instance = (typeof(p->instance))1;
  p->io_timeout = (typeof(p->io_timeout))1;
  cyfw_init_cyfw_v3(&p->ka_cmd, depth > 0 ? depth - 1 : 0);
  p->ka_last_check_time = (typeof(p->ka_last_check_time))1;
  p->ka_work = (typeof(p->ka_work))1;
  p->lock = (typeof(p->lock))1;
  p->namespaces = (typeof(p->namespaces))1;
  p->namespaces_lock = (typeof(p->namespaces_lock))1;
  p->numa_node = (typeof(p->numa_node))1;
  p->opcode = (typeof(p->opcode))1;
  p->ops = (typeof(p->ops))1;
  p->parent = (typeof(p->parent))1;
  p->passthru_err_log_enabled = (typeof(p->passthru_err_log_enabled))1;
  p->quirks = (typeof(p->quirks))1;
  p->release = (typeof(p->release))1;
  p->scan_lock = (typeof(p->scan_lock))1;
  p->scan_work = (typeof(p->scan_work))1;
  p->srcu = (typeof(p->srcu))1;
  p->state = (typeof(p->state))1;
  p->state_wq = (typeof(p->state_wq))1;
}
static uint64_t cyfw_hash_bytes(const void *p, size_t n) { const unsigned char *b = (const unsigned char*)p; uint64_t h = 1469598103934665603ULL; for (size_t i = 0; i < n; i++) { h ^= b[i]; h *= 1099511628211ULL; } return h; }
int main(int argc, char **argv) {
  for (size_t cyfw_j = 0; cyfw_j < sizeof(cyfw_safe_area) / 8; cyfw_j++) ((uintptr_t*)cyfw_safe_area)[cyfw_j] = (uintptr_t)cyfw_safe_area;
  for (size_t cyfw_j = 0; cyfw_j < sizeof(cyfw_scratch_area) / 8; cyfw_j++) ((uintptr_t*)cyfw_scratch_area)[cyfw_j] = (uintptr_t)cyfw_scratch_area;
  static unsigned char cyfw_arg_0[sizeof(struct nvme_ctrl) + 64] __attribute__((aligned(16))); memset(cyfw_arg_0, 0, sizeof(cyfw_arg_0));
  static unsigned char cyfw_arg_1[sizeof(struct device) + 64] __attribute__((aligned(16))); memset(cyfw_arg_1, 0, sizeof(cyfw_arg_1));
  static unsigned char cyfw_arg_2[sizeof(struct nvme_ctrl_ops) + 64] __attribute__((aligned(16))); memset(cyfw_arg_2, 0, sizeof(cyfw_arg_2));
  int64_t cyfw_arg_3 = 0;
  long long start = 55555, count = 1;
  for (long long it = start; it < start + count; it++) {
    cyfw_rng_state = 0x9e3779b97f4a7c15ULL ^ (uint64_t)(it * 0x100000001b3ULL);
    if (!cyfw_rng_state) cyfw_rng_state = 1;
    cyfw_alloc_step = 0; cyfw_pool_off = 0; cyfw_dma_active_n = 0; cyfw_lazy_reset();
    cyfw_arg_0[0] = 0; cyfw_init_nvme_ctrl((struct nvme_ctrl*)cyfw_arg_0, 3);
    cyfw_arg_1[0] = 0; cyfw_init_device((struct device*)cyfw_arg_1, 3);
    cyfw_arg_2[0] = 0; cyfw_init_nvme_ctrl_ops((struct nvme_ctrl_ops*)cyfw_arg_2, 3);
    for (int cyfw_step = 0; cyfw_step < 4; cyfw_step++) {
      cyfw_alloc_step = 0; cyfw_pool_off = 0;
      memset(&cyfw_faults, 0, sizeof(cyfw_faults));
      uint64_t ft = cyfw_rnd();
      cyfw_faults.mmio_stuck = ((ft >> (cyfw_step * 2)) & 0xf) == 0;
      cyfw_faults.mmio_torn = ((ft >> (4 + cyfw_step * 2)) & 0xf0) == 0x10;
      cyfw_faults.alloc_fail_step = ((ft >> (16 + cyfw_step)) & 0x1f) == 0 ? (unsigned)((ft >> 21) % 8 + 1) : 0;
      cyfw_faults.dma_reorder = ((ft >> (24 + cyfw_step * 2)) & 0x3) == 0;
      cyfw_faults.irq_dropped = ((ft >> (32 + cyfw_step * 2)) & 0x3) == 0;
        cyfw_arg_3 = (int64_t)cyfw_scalar_edges[(cyfw_rnd() + cyfw_step + 3) % (sizeof(cyfw_scalar_edges)/sizeof(cyfw_scalar_edges[0]))];
      uint64_t cyfw_hash_before = cyfw_hash_bytes(cyfw_arg_0, sizeof(struct nvme_ctrl));
      size_t cyfw_dma_before = cyfw_dma_active_n;
      int64_t cyfw_ret = (int64_t)(nvme_init_ctrl((struct nvme_ctrl*)cyfw_arg_0, (struct device*)cyfw_arg_1, (struct nvme_ctrl_ops*)cyfw_arg_2, cyfw_arg_3));
      (void)cyfw_ret;
      if (cyfw_ret < 0 && cyfw_hash_before != cyfw_hash_bytes(cyfw_arg_0, sizeof(struct nvme_ctrl))) cyfw_dma_fail("init_state_restore_diff");
      if (cyfw_ret < 0 && cyfw_dma_active_n > cyfw_dma_before) cyfw_dma_fail("leaked_dma_on_error");
    }
  }
  return 0;
}
