#include <stdint.h>
#define IMAN_IP 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ir__ip_autoclear;
  int64_t ir__ir_set__iman;
  int64_t mmio_in_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_in_1;
} St_xhci_clear_interrupt_pending;
St_xhci_clear_interrupt_pending xhci_clear_interrupt_pending(St_xhci_clear_interrupt_pending s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ir__ip_autoclear, int64_t in_ir__ir_set__iman, int64_t in_mmio_in_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_in_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!in_ir__ip_autoclear) {int64_t lv_iman_v0_0 = 0; int64_t lv_iman_v1_1 = (in_mmio_in_0); int64_t lv_iman_v2_2 = ((lv_iman_v1_1) | (IMAN_IP));  s.mmio_out_0 ^= (((lv_iman_v2_2)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); in_mmio_in_1;  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
