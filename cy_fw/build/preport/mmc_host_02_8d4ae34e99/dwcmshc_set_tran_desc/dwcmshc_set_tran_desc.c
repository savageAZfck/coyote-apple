#include <stdint.h>
#define SZ_128M 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t desc;
  int64_t cq_host__trans_desc_len;
  int64_t ext_ret_0;
} St_dwcmshc_set_tran_desc;
St_dwcmshc_set_tran_desc dwcmshc_set_tran_desc(St_dwcmshc_set_tran_desc s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_desc, int64_t in_cq_host__trans_desc_len, int64_t in_ext_ret_0, int64_t addr, int64_t len, int64_t end, int64_t dma64) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_tmplen_v0_0 = 0; int64_t lv_offset_v0_1 = 0;  if ((!len || in_ext_ret_0)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_offset_v1_2 = (addr & (SZ_128M - 1)); int64_t lv_tmplen_v1_3 = (SZ_128M - lv_offset_v1_2);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); addr += lv_tmplen_v1_3; len -= lv_tmplen_v1_3; *s.desc ^= ((((in_desc) + (in_cq_host__trans_desc_len))) ^ in_desc); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
