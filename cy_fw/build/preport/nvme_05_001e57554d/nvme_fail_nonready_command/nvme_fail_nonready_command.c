#include <stdint.h>
#define BLK_STS_RESOURCE 0
#define NVME_CTRL_DEAD 0
#define NVME_CTRL_DELETING 0
#define NVME_CTRL_DELETING_NOIO 0
#define REQ_NVME_MPATH 0
#define RQF_DONTPREP 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl;
  int64_t ctrl__flags;
  int64_t rq;
  int64_t rq__cmd_flags;
  int64_t rq__rq_flags;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_nvme_fail_nonready_command;
St_nvme_fail_nonready_command nvme_fail_nonready_command(St_nvme_fail_nonready_command s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl, int64_t in_ctrl__flags, int64_t in_rq, int64_t in_rq__cmd_flags, int64_t in_rq__rq_flags, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

enum nvme_ctrl_state state = in_ext_ret_0; if (state != NVME_CTRL_DELETING_NOIO &&
	    state != NVME_CTRL_DELETING &&
	    state != NVME_CTRL_DEAD &&
	    !in_ext_ret_1 &&
	    !in_ext_ret_2 && !(in_rq__cmd_flags & REQ_NVME_MPATH)) { s.ret ^= (((BLK_STS_RESOURCE)) ^ in_ret); } else { if (!(in_rq__rq_flags & RQF_DONTPREP)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((in_ext_ret_3)) ^ in_ret); }
  return s;
}
