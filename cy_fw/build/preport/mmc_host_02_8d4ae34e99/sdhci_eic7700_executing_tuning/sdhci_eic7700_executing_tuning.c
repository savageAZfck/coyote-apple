#include <stdint.h>
#define AT_CTRL_SW_TUNE_EN 0
#define MMC_CAP2_NO_SD 0
#define MMC_CAP2_NO_SDIO 0
#define SDHCI_CTRL_TUNED_CLK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__vendor_specific_area1;
  int64_t host__mmc__caps2;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_sdhci_eic7700_executing_tuning;
St_sdhci_eic7700_executing_tuning sdhci_eic7700_executing_tuning(St_sdhci_eic7700_executing_tuning s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__vendor_specific_area1, int64_t in_host__mmc__caps2, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t opcode) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_emmc_caps_v0_0 = MMC_CAP2_NO_SD | MMC_CAP2_NO_SDIO;  int64_t ret = 0;int64_t lv_ctrl_v0_1 = 0; int64_t lv_val_v0_2 = 0; int64_t lv_ctrl_v1_3 = (in_ext_ret_0); int64_t lv_ctrl_v2_4 = ((lv_ctrl_v1_3) & (~SDHCI_CTRL_TUNED_CLK));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_val_v1_5 = (in_ext_ret_1); int64_t lv_val_v2_6 = ((lv_val_v1_5) | (AT_CTRL_SW_TUNE_EN));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if ((in_host__mmc__caps2 & lv_emmc_caps_v0_0) == lv_emmc_caps_v0_0) { ret = in_ext_ret_2; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { ret = in_ext_ret_3; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else { ret = in_ext_ret_3; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
