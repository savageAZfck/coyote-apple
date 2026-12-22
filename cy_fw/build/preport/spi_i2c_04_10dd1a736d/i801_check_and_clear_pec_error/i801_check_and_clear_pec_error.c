#include <stdint.h>
#define EBADMSG 0
#define FEATURE_SMBUS_PEC 0
#define SMBAUXSTS_CRCE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv__features;
  int64_t priv;
  int64_t ext_ret_0;
  int64_t mmio_in_0;
  int64_t ext_ret_1;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_i801_check_and_clear_pec_error;
St_i801_check_and_clear_pec_error i801_check_and_clear_pec_error(St_i801_check_and_clear_pec_error s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv__features, int64_t in_priv, int64_t in_ext_ret_0, int64_t in_mmio_in_0, int64_t in_ext_ret_1, int64_t in_mmio_out_0, int64_t in_mmio_addr_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_status_v0_0 = 0;  if (!(in_priv__features & FEATURE_SMBUS_PEC)) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_status_v1_1 = (in_mmio_in_0 & SMBAUXSTS_CRCE);  if (lv_status_v1_1) { s.mmio_out_0 ^= (((lv_status_v1_1)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.ret ^= (((-EBADMSG)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
