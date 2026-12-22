#include <stdint.h>
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__cntlid;
  int64_t id__cntlid;
  int64_t ctrl__device;
  int64_t ctrl;
  int64_t ctrl__kas;
  int64_t ctrl__ioccsz;
  int64_t ctrl__iorcsz;
  int64_t ctrl__maxcmd;
  int64_t ctrl__sqsize;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_nvme_check_ctrl_fabric_info;
St_nvme_check_ctrl_fabric_info nvme_check_ctrl_fabric_info(St_nvme_check_ctrl_fabric_info s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__cntlid, int64_t in_id__cntlid, int64_t in_ctrl__device, int64_t in_ctrl, int64_t in_ctrl__kas, int64_t in_ctrl__ioccsz, int64_t in_ctrl__iorcsz, int64_t in_ctrl__maxcmd, int64_t in_ctrl__sqsize, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (in_ctrl__cntlid != (in_id__cntlid)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { if (!in_ext_ret_0 && !in_ctrl__kas) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { if (in_ext_ret_1 && in_ctrl__ioccsz < 4) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { if (in_ext_ret_2 && in_ctrl__iorcsz < 1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { if (!in_ctrl__maxcmd) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ctrl__maxcmd ^= (((in_ctrl__sqsize + 1)) ^ in_ctrl__maxcmd); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((0)) ^ in_ret); } } } }
  return s;
}
