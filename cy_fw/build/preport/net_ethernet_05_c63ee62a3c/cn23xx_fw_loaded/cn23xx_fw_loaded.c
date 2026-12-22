#include <stdint.h>
#define SCR2_BIT_FW_LOADED 0
#define ULL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t oct__adapter_refcount;
  int64_t oct;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_cn23xx_fw_loaded;
St_cn23xx_fw_loaded cn23xx_fw_loaded(St_cn23xx_fw_loaded s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_oct__adapter_refcount, int64_t in_oct, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_val_v0_0 = 0;  if (in_ext_ret_0 > 1) { s.ret ^= (((1)) ^ in_ret); } else {int64_t lv_val_v1_1 = (in_ext_ret_1);  s.ret ^= ((((lv_val_v1_1 >> SCR2_BIT_FW_LOADED) & 1ULL)) ^ in_ret); }
  return s;
}
