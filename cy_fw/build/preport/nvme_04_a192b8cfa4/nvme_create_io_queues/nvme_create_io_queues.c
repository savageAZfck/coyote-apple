#include <stdint.h>
#define ENOMEM 0
#define HCTX_TYPE_DEFAULT 0
#define HCTX_TYPE_POLL 0
#define HCTX_TYPE_READ 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__ctrl;
  int64_t dev__max_qid;
  int64_t dev;
  int64_t dev__q_depth;
  int64_t dev__io_queues;
  int64_t dev__online_queues;
  int64_t dev__queues;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_nvme_create_io_queues;
St_nvme_create_io_queues nvme_create_io_queues(St_nvme_create_io_queues s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__ctrl, int64_t in_dev__max_qid, int64_t in_dev, int64_t in_dev__q_depth, int64_t in_dev__io_queues, int64_t in_dev__online_queues, int64_t in_dev__queues, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_i_v0_0 = 0; int64_t lv_max_v0_1 = 0; int64_t lv_rw_queues_v0_2 = 0;  int64_t ret = 0; for(lv_i_v0_0 = in_dev__ctrl.queue_count; lv_i_v0_0 <= in_dev__max_qid; lv_i_v0_0++) {
		if(in_ext_ret_0) {
			ret = -ENOMEM;
			break;
		}
	}int64_t lv_max_v1_3 = (in_ext_ret_1);  if (lv_max_v1_3 != 1 && in_dev__io_queues[HCTX_TYPE_POLL]) {int64_t lv_rw_queues_v1_4 = (in_dev__io_queues[HCTX_TYPE_DEFAULT] +
				in_dev__io_queues[HCTX_TYPE_READ]);   } else {int64_t lv_rw_queues_v2_5 = (lv_max_v1_3);   } for(lv_i_v0_0 = in_dev__online_queues; lv_i_v0_0 <= lv_max_v1_3; lv_i_v0_0++) {int64_t lv_polled_v0_6 = lv_i_v0_0 > lv_rw_queues_v2_5; 

		ret = in_ext_ret_2;
		if(ret)
			break;
	} s.ret ^= (((ret >= 0 ? 0 : ret)) ^ in_ret);
  return s;
}
