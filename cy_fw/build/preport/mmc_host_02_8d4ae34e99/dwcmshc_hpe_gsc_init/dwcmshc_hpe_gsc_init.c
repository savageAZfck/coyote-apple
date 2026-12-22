#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t dev__of_node;
  int64_t dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_dwcmshc_hpe_gsc_init;
St_dwcmshc_hpe_gsc_init dwcmshc_hpe_gsc_init(St_dwcmshc_hpe_gsc_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_dev__of_node, int64_t in_dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_reg_offset_v0_0 = 0;  ; int64_t ret; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); soc_ctrl = in_ext_ret_0; if (((soc_ctrl) < 0)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= ((((soc_ctrl))) ^ in_ret); } else { ret = in_ext_ret_1; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
