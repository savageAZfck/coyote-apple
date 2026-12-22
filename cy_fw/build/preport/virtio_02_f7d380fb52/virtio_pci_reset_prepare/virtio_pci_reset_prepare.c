#include <stdint.h>
#define EOPNOTSUPP 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t pci_dev__vdev;
  int64_t pci_dev__dev;
  int64_t pci_dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_virtio_pci_reset_prepare;
St_virtio_pci_reset_prepare virtio_pci_reset_prepare(St_virtio_pci_reset_prepare s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_pci_dev__vdev, int64_t in_pci_dev__dev, int64_t in_pci_dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; int64_t ret = 0; ret = in_ext_ret_0; if (ret) { if (ret != -EOPNOTSUPP) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((0)) ^ in_ret); } else { if (in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } }
  return s;
}
