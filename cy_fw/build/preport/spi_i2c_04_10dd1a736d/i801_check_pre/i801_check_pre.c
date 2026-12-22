#include <stdint.h>
#define EBUSY 0
#define SMBHSTSTS_HOST_BUSY 0
#define STATUS_FLAGS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv;
  int64_t priv__pci_dev;
  int64_t ext_ret_0;
  int64_t mmio_in_0;
  int64_t ext_ret_1;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t ext_ret_2;
} St_i801_check_pre;
St_i801_check_pre i801_check_pre(St_i801_check_pre s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv, int64_t in_priv__pci_dev, int64_t in_ext_ret_0, int64_t in_mmio_in_0, int64_t in_ext_ret_1, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_status_v0_0 = 0; int64_t lv_result_v0_1 = 0; int64_t lv_status_v1_2 = (in_mmio_in_0);  if (lv_status_v1_2 & SMBHSTSTS_HOST_BUSY) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EBUSY)) ^ in_ret); } else {int64_t lv_status_v2_3 = ((lv_status_v1_2) & (STATUS_FLAGS));  if (lv_status_v2_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_0 ^= (((lv_status_v2_3)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_result_v1_4 = (in_ext_ret_2);  if (lv_result_v1_4) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((0)) ^ in_ret); }
  return s;
}
