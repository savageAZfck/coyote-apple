/* generated deterministic fault-injection hooks (cy-fw) */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "linux_kernel_shim.h"

struct cyfw_fault_state cyfw_faults;
static unsigned long long cyfw_alloc_step;
void *cyfw_kmalloc(size_t n) {
    cyfw_alloc_step++;
    if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL;
    return malloc(n ? n : 1);
}
void *cyfw_kzalloc(size_t n) {
    cyfw_alloc_step++;
    if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL;
    void *p = calloc(1, n ? n : 1);
    return p;
}
void cyfw_kfree(const void *p) { free((void *)p); }
void *cyfw_dma_alloc_coherent(size_t n, dma_addr_t *h) {
    void *p = cyfw_kzalloc(n);
    if (h) *h = (dma_addr_t)(uintptr_t)p;
    return p;
}
void cyfw_dma_free_coherent(void *v, size_t n, dma_addr_t h) { (void)n; (void)h; cyfw_kfree(v); }
dma_addr_t cyfw_dma_map_single(void *p, size_t s) { return (dma_addr_t)(uintptr_t)p ^ (dma_addr_t)s; }
void cyfw_dma_unmap_single(dma_addr_t a, size_t s) { (void)a; (void)s; }
dma_addr_t cyfw_dma_map_page(size_t s) { return 0x1000ULL + s; }
int cyfw_dma_map_sg(int n) { return n; }
void cyfw_dma_unmap_sg(int n) { (void)n; }
u8 cyfw_readb(const volatile void *a) { return a ? *(const volatile u8 *)a : 0; }
u16 cyfw_readw(const volatile void *a) { return a ? *(const volatile u16 *)a : 0; }
u32 cyfw_readl(const volatile void *a) { return a ? *(const volatile u32 *)a : 0; }
u64 cyfw_readq(const volatile void *a) { return a ? *(const volatile u64 *)a : 0; }
void cyfw_writeb(u8 v, volatile void *a) { if (a) *(volatile u8 *)a = v; }
void cyfw_writew(u16 v, volatile void *a) { if (a) *(volatile u16 *)a = v; }
void cyfw_writel(u32 v, volatile void *a) { if (a) *(volatile u32 *)a = v; }
void cyfw_writeq(u64 v, volatile void *a) { if (a) *(volatile u64 *)a = v; }
