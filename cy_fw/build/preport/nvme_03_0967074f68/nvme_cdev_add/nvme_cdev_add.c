#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t cdev_device__devt;
  int64_t cdev_device__class;
  int64_t cdev_device__release;
  int64_t cdev_device;
  int64_t cdev;
  int64_t fops;
  int64_t cdev__owner;
  int64_t owner;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_nvme_cdev_add;
St_nvme_cdev_add nvme_cdev_add(St_nvme_cdev_add s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_cdev_device__devt, int64_t in_cdev_device__class, int64_t in_cdev_device__release, int64_t in_cdev_device, int64_t in_cdev, int64_t in_fops, int64_t in_cdev__owner, int64_t in_owner, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_minor_v0_0, ret;int64_t lv_minor_v1_1 = (in_ext_ret_0);  if (lv_minor_v1_1 < 0) { s.ret ^= (((lv_minor_v1_1)) ^ in_ret); } else { s.cdev_device__devt ^= (((in_ext_ret_2)) ^ in_cdev_device__devt); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.cdev_device__class ^= (((&nvme_ns_chr_class)) ^ in_cdev_device__class); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.cdev_device__release ^= (((nvme_cdev_rel)) ^ in_cdev_device__release); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.cdev__owner ^= (((in_owner)) ^ in_cdev__owner); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); ret = in_ext_ret_3; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); }
  return s;
}
