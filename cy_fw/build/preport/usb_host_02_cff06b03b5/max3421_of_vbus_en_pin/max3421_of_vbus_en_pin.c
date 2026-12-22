#include <stdint.h>
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t pdata;
  int64_t dev__of_node;
  int64_t dev;
  int64_t pdata__vbus_gpout;
  int64_t pdata__vbus_active_level;
  int64_t ext_ret_0;
} St_max3421_of_vbus_en_pin;
St_max3421_of_vbus_en_pin max3421_of_vbus_en_pin(St_max3421_of_vbus_en_pin s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_pdata, int64_t in_dev__of_node, int64_t in_dev, int64_t in_pdata__vbus_gpout, int64_t in_pdata__vbus_active_level, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_retval_v0_0 = 0;  int64_t value[2]; if (!in_pdata) { s.ret ^= (((-EINVAL)) ^ in_ret); } else {int64_t lv_retval_v1_1 = (in_ext_ret_0);  if (lv_retval_v1_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_retval_v1_1)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.pdata__vbus_gpout ^= (((value[0])) ^ in_pdata__vbus_gpout); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.pdata__vbus_active_level ^= (((value[1])) ^ in_pdata__vbus_active_level); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
