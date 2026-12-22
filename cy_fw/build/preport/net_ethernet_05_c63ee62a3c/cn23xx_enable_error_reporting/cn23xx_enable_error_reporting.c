#include <stdint.h>
#define CN23XX_CONFIG_PCIE_DEVCTL_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t oct__pci_dev;
  int64_t oct__pci_dev__dev;
  int64_t oct__octeon_id;
} St_cn23xx_enable_error_reporting;
St_cn23xx_enable_error_reporting cn23xx_enable_error_reporting(St_cn23xx_enable_error_reporting s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_oct__pci_dev, int64_t in_oct__pci_dev__dev, int64_t in_oct__octeon_id) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_regval_v0_0 = 0; int64_t lv_uncorrectable_err_mask_v0_1 = 0; int64_t lv_corrtable_err_status_v0_2 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (lv_regval_v0_0 & CN23XX_CONFIG_PCIE_DEVCTL_MASK) {int64_t lv_uncorrectable_err_mask_v1_3 = (0); int64_t lv_corrtable_err_status_v1_4 = (0);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_regval_v1_5 = ((lv_regval_v0_0) | (0xf));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
