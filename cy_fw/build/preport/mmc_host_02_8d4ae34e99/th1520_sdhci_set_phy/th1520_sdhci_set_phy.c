#include <stdint.h>
#define DWCMSHC_CARD_IS_EMMC 0
#define MMC_CAP2_NO_SD 0
#define MMC_CAP2_NO_SDIO 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__mmc__caps2;
  int64_t host__vendor_specific_area1;
  int64_t ext_ret_0;
} St_th1520_sdhci_set_phy;
St_th1520_sdhci_set_phy th1520_sdhci_set_phy(St_th1520_sdhci_set_phy s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__mmc__caps2, int64_t in_host__vendor_specific_area1, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_emmc_caps_v0_0 = MMC_CAP2_NO_SD | MMC_CAP2_NO_SDIO; int64_t lv_emmc_ctrl_v0_1 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if ((in_host__mmc__caps2 & lv_emmc_caps_v0_0) == lv_emmc_caps_v0_0) {int64_t lv_emmc_ctrl_v1_2 = (in_ext_ret_0); int64_t lv_emmc_ctrl_v2_3 = ((lv_emmc_ctrl_v1_2) | (DWCMSHC_CARD_IS_EMMC));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
