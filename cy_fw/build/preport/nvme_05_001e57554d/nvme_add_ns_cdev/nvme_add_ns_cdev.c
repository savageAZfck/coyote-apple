#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ns__cdev_device;
  int64_t ns__ctrl__device;
  int64_t ns__ctrl__instance;
  int64_t ns__head__instance;
  int64_t ns__cdev;
  int64_t ns__ctrl__ops__module;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_add_ns_cdev;
St_nvme_add_ns_cdev nvme_add_ns_cdev(St_nvme_add_ns_cdev s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ns__cdev_device, int64_t in_ns__ctrl__device, int64_t in_ns__ctrl__instance, int64_t in_ns__head__instance, int64_t in_ns__cdev, int64_t in_ns__ctrl__ops__module, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t ret; in_ns__cdev_device.parent = in_ns__ctrl__device; ret = in_ext_ret_0; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.ret ^= (((in_ext_ret_1)) ^ in_ret); }
  return s;
}
