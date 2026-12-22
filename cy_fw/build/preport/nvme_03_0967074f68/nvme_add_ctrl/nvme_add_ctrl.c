#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__device;
  int64_t ctrl__instance;
  int64_t ctrl__cdev;
  int64_t ctrl__ops__module;
  int64_t ctrl__device__power;
  int64_t ctrl__fault_inject;
  int64_t ctrl;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_nvme_add_ctrl;
St_nvme_add_ctrl nvme_add_ctrl(St_nvme_add_ctrl s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__device, int64_t in_ctrl__instance, int64_t in_ctrl__cdev, int64_t in_ctrl__ops__module, int64_t in_ctrl__device__power, int64_t in_ctrl__fault_inject, int64_t in_ctrl, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t ret; ret = in_ext_ret_0; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_ctrl__cdev.owner = in_ctrl__ops__module; ret = in_ext_ret_1; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { in_ctrl__device__power.set_latency_tolerance = nvme_set_latency_tolerance; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
