#include <stdint.h>
#define TRB_CYCLE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t start_trb__field;
  int64_t xhci;
} St_giveback_first_trb;
St_giveback_first_trb giveback_first_trb(St_giveback_first_trb s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_start_trb__field, int64_t in_xhci, int64_t slot_id, int64_t ep_index, int64_t stream_id, int64_t start_cycle) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.barrier_seq ^= (((in_barrier_seq + 1)) ^ in_barrier_seq); if (start_cycle) { in_start_trb__field[3] |= (start_cycle);  } else { in_start_trb__field[3] &= (~TRB_CYCLE);  } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
