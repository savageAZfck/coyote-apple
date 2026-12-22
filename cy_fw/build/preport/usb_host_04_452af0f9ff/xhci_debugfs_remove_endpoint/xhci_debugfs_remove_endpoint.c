#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev;
  int64_t dev__eps;
  int64_t epriv__root;
} St_xhci_debugfs_remove_endpoint;
St_xhci_debugfs_remove_endpoint xhci_debugfs_remove_endpoint(St_xhci_debugfs_remove_endpoint s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev, int64_t in_dev__eps, int64_t in_epriv__root, int64_t ep_index) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; if (!in_dev || !in_dev__eps[ep_index]) { s.ret ^= (((0)) ^ in_ret); } else { epriv = in_dev__eps[ep_index]; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_dev__eps[ep_index] = 0; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
