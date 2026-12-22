#include <stdint.h>
#define CV18XX_EMMC_FUNC_EN 0
#define CV18XX_LATANCY_1T 0
#define CV18XX_PHY_RX_DLY_MSK 0
#define CV18XX_PHY_RX_SRC_INVERT_RX_CLK 0
#define CV18XX_PHY_RX_SRC_MSK 0
#define CV18XX_PHY_TX_BPS 0
#define CV18XX_PHY_TX_DLY_MSK 0
#define CV18XX_PHY_TX_SRC_INVERT_CLK_TX 0
#define CV18XX_PHY_TX_SRC_MSK 0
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
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_cv18xx_sdhci_reset;
St_cv18xx_sdhci_reset cv18xx_sdhci_reset(St_cv18xx_sdhci_reset s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__mmc__caps2, int64_t in_host__vendor_specific_area1, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t mask) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_val_v0_0 = 0; int64_t lv_emmc_caps_v0_1 = MMC_CAP2_NO_SD | MMC_CAP2_NO_SDIO;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if ((in_host__mmc__caps2 & lv_emmc_caps_v0_1) == lv_emmc_caps_v0_1) {int64_t lv_val_v1_2 = (in_ext_ret_0); int64_t lv_val_v2_3 = ((lv_val_v1_2) | (CV18XX_EMMC_FUNC_EN));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_val_v3_4 = (in_ext_ret_1); int64_t lv_val_v4_5 = ((lv_val_v3_4) | (CV18XX_LATANCY_1T));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_val_v5_6 = (in_ext_ret_2); int64_t lv_val_v6_7 = ((lv_val_v5_6) | (CV18XX_PHY_TX_BPS));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_val_v7_8 = ((((0) & (CV18XX_PHY_TX_DLY_MSK) ) |
		((CV18XX_PHY_TX_SRC_INVERT_CLK_TX) & (CV18XX_PHY_TX_SRC_MSK) ) |
		((0) & (CV18XX_PHY_RX_DLY_MSK) ) |
		((CV18XX_PHY_RX_SRC_INVERT_RX_CLK) & (CV18XX_PHY_RX_SRC_MSK) )));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
