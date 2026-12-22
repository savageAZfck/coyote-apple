#include <stdint.h>
#define PCI_ERS_RESULT_CAN_RECOVER 0
#define PCI_ERS_RESULT_DISCONNECT 0
#define PCI_ERS_RESULT_NEED_RESET 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t pdev__ctrl;
  int64_t pdev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_error_detected;
St_nvme_error_detected nvme_error_detected(St_nvme_error_detected s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_pdev__ctrl, int64_t in_pdev, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t state) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (((state) == (pci_channel_io_normal))) { s.ret ^= (((PCI_ERS_RESULT_CAN_RECOVER)) ^ in_ret); } else { if (((state) == (pci_channel_io_frozen))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((PCI_ERS_RESULT_DISCONNECT)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((PCI_ERS_RESULT_NEED_RESET)) ^ in_ret); } } else { if (((state) == (pci_channel_io_perm_failure))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((PCI_ERS_RESULT_DISCONNECT)) ^ in_ret); } else { s.ret ^= (((PCI_ERS_RESULT_NEED_RESET)) ^ in_ret); } } }
  return s;
}
