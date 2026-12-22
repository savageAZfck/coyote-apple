#include <stdint.h>
#define COMP_STALL_ERROR 0
#define COMP_STOPPED 0
#define COMP_STOPPED_LENGTH_INVALID 0
#define COMP_STOPPED_SHORT_PACKET 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xhci;
  int64_t ep__vdev__out_ctx;
  int64_t ep__ep_index;
  int64_t td;
  int64_t ep;
  int64_t ep_ring;
  int64_t td__status;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_finish_td;
St_finish_td finish_td(St_finish_td s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xhci, int64_t in_ep__vdev__out_ctx, int64_t in_ep__ep_index, int64_t in_td, int64_t in_ep, int64_t in_ep_ring, int64_t in_td__status, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t trb_comp_code) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ep_ctx = in_ext_ret_0; if (((trb_comp_code) == (COMP_STOPPED_LENGTH_INVALID))) { s.ret ^= (((0)) ^ in_ret); } else { if (((trb_comp_code) == (COMP_STOPPED_SHORT_PACKET))) { s.ret ^= (((0)) ^ in_ret); } else { if (((trb_comp_code) == (COMP_STOPPED))) { s.ret ^= (((0)) ^ in_ret); } else { if (in_ext_ret_1) { if (!(in_ep__ep_index == 0 && trb_comp_code == COMP_STALL_ERROR)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } } }
  return s;
}
