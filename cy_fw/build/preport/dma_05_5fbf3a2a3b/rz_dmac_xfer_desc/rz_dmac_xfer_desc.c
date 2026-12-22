#include <stdint.h>
#define EINVAL 0
#define RZ_DMAC_DESC_MEMCPY 0
#define RZ_DMAC_DESC_SLAVE_SG 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__vc;
  int64_t vd__node;
  int64_t chan__type;
  int64_t chan;
  int64_t ext_ret_0;
} St_rz_dmac_xfer_desc;
St_rz_dmac_xfer_desc rz_dmac_xfer_desc(St_rz_dmac_xfer_desc s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__vc, int64_t in_vd__node, int64_t in_chan__type, int64_t in_chan, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; vd = in_ext_ret_0; if (!vd) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (((in_chan__type) == (RZ_DMAC_DESC_MEMCPY))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (((in_chan__type) == (RZ_DMAC_DESC_SLAVE_SG))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.ret ^= (((-EINVAL)) ^ in_ret); } } }
  return s;
}
