#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev;
  int64_t dev__dev_info;
  int64_t skb;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_qede_select_queue;
St_qede_select_queue qede_select_queue(St_qede_select_queue s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev, int64_t in_dev__dev_info, int64_t in_skb, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_total_txq_v0_0 = 0; int64_t lv_total_txq_v1_1 = (in_ext_ret_0 * in_dev__dev_info.num_tc);  s.ret ^= (((in_ext_ret_1 ?
		in_ext_ret_2 % lv_total_txq_v1_1 :  0)) ^ in_ret);
  return s;
}
