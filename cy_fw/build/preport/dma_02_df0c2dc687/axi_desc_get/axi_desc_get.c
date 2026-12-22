#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__desc_pool;
  int64_t chan;
  int64_t chan__descs_allocated;
  int64_t addr;
  int64_t ext_ret_0;
} St_*axi_desc_get;
St_*axi_desc_get *axi_desc_get(St_*axi_desc_get s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__desc_pool, int64_t in_chan, int64_t in_chan__descs_allocated, int64_t in_addr, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_phys_v0_0 = 0;  lli = in_ext_ret_0; if ((!lli)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); *s.addr ^= (((lv_phys_v0_0)) ^ in_addr); s.ret ^= (((lli)) ^ in_ret); }
  return s;
}
