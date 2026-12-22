#include <stdint.h>
#define ERST_DESI_MASK 0
#define ERST_EHB 0
#define ERST_PTR_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xhci;
  int64_t ir__ir_set__erst_dequeue;
  int64_t ir__event_ring__deq_seg;
  int64_t ir__event_ring__dequeue;
  int64_t ir__event_ring__deq_seg__num;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_xhci_update_erst_dequeue;
St_xhci_update_erst_dequeue xhci_update_erst_dequeue(St_xhci_update_erst_dequeue s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xhci, int64_t in_ir__ir_set__erst_dequeue, int64_t in_ir__event_ring__deq_seg, int64_t in_ir__event_ring__dequeue, int64_t in_ir__event_ring__deq_seg__num, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t clear_ehb) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_temp_64_v0_0 = 0; int64_t lv_deq_v0_1 = 0; int64_t lv_temp_64_v1_2 = (in_ext_ret_0); int64_t lv_deq_v1_3 = (in_ext_ret_1);  if (lv_deq_v1_3 == 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if ((lv_temp_64_v1_2 & ERST_PTR_MASK) == (lv_deq_v1_3 & ERST_PTR_MASK) && !clear_ehb) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_temp_64_v2_4 = (in_ir__event_ring__deq_seg__num & ERST_DESI_MASK); int64_t lv_temp_64_v3_5 = ((lv_temp_64_v2_4) | (lv_deq_v1_3 & ERST_PTR_MASK));  if (clear_ehb) {int64_t lv_temp_64_v4_6 = ((lv_temp_64_v3_5) | (ERST_EHB));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
