#include <stdint.h>
#define UINT_MAX 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__cap;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_mps_to_sectors;
St_nvme_mps_to_sectors nvme_mps_to_sectors(St_nvme_mps_to_sectors s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__cap, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t units) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_page_shift_v0_0 = in_ext_ret_0 + 12; int64_t lv_val_v0_1 = 0;  if (in_ext_ret_1) { s.ret ^= (((UINT_MAX)) ^ in_ret); } else { s.ret ^= (((lv_val_v0_1)) ^ in_ret); }
  return s;
}
