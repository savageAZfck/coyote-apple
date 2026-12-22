#include <stdint.h>
#define IRQ_NONE 0
#define VIRTIO_PCI_ISR_CONFIG 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t opaque__isr;
  int64_t opaque;
  int64_t mmio_in_0;
  int64_t ext_ret_0;
} St_vp_interrupt;
St_vp_interrupt vp_interrupt(St_vp_interrupt s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_opaque__isr, int64_t in_opaque, int64_t in_mmio_in_0, int64_t in_ext_ret_0, int64_t irq) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_isr_v0_0 = 0; int64_t lv_isr_v1_1 = (in_mmio_in_0);  if (!lv_isr_v1_1) { s.ret ^= (((IRQ_NONE)) ^ in_ret); } else { if (lv_isr_v1_1 & VIRTIO_PCI_ISR_CONFIG) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((in_ext_ret_0)) ^ in_ret); }
  return s;
}
