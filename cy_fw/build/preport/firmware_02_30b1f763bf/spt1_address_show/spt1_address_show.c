#include <stdint.h>
#define EIO 0
#define ENODEV 0
#define INVALID_SPT_ADDRESS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev;
  int64_t dev__spt1_address;
  int64_t buf;
  int64_t ext_ret_0;
} St_spt1_address_show;
St_spt1_address_show spt1_address_show(St_spt1_address_show s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev, int64_t in_dev__spt1_address, int64_t in_buf, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (!in_dev) { s.ret ^= (((-ENODEV)) ^ in_ret); } else { if (in_dev__spt1_address == INVALID_SPT_ADDRESS) { s.ret ^= (((-EIO)) ^ in_ret); } else { s.ret ^= (((in_ext_ret_0)) ^ in_ret); } }
  return s;
}
