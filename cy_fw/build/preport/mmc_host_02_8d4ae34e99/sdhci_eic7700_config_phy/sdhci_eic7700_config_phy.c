#include <stdint.h>
#define DWCMSHC_CARD_IS_EMMC 0
#define MMC_CAP2_NO_SD 0
#define MMC_CAP2_NO_SDIO 0
#define PHY_CNFG_PAD_SN_MASK 0
#define PHY_CNFG_PAD_SP_MASK 0
#define PHY_PAD_RXSEL_1V8 0
#define PHY_PAD_TXSLEW_CTRL_N_MASK 0
#define PHY_PAD_TXSLEW_CTRL_N_SG2042 0
#define PHY_PAD_TXSLEW_CTRL_P_MASK 0
#define PHY_PAD_WEAKPULL_MASK 0
#define PHY_PAD_WEAKPULL_PULLUP 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__drive_impedance;
  int64_t host__mmc__caps2;
  int64_t host;
  int64_t host__vendor_specific_area1;
  int64_t host__delay_line;
  int64_t ext_ret_0;
} St_sdhci_eic7700_config_phy;
St_sdhci_eic7700_config_phy sdhci_eic7700_config_phy(St_sdhci_eic7700_config_phy s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__drive_impedance, int64_t in_host__mmc__caps2, int64_t in_host, int64_t in_host__vendor_specific_area1, int64_t in_host__delay_line, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_emmc_caps_v0_0 = MMC_CAP2_NO_SD | MMC_CAP2_NO_SDIO;  ;int64_t lv_val_v0_1 = 0; int64_t lv_drv_v0_2 = 0; int64_t lv_drv_v1_3 = (((in_host__drive_impedance & 0xF) & (PHY_CNFG_PAD_SP_MASK) )); int64_t lv_drv_v2_4 = ((lv_drv_v1_3) | ((((in_host__drive_impedance >> 4) & 0xF) & (PHY_CNFG_PAD_SN_MASK) )));  if ((in_host__mmc__caps2 & lv_emmc_caps_v0_0) == lv_emmc_caps_v0_0) {int64_t lv_val_v1_5 = (in_ext_ret_0); int64_t lv_val_v2_6 = ((lv_val_v1_5) | (DWCMSHC_CARD_IS_EMMC));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_val_v3_7 = (((PHY_PAD_TXSLEW_CTRL_N_SG2042) & (PHY_PAD_TXSLEW_CTRL_P_MASK) )); int64_t lv_val_v4_8 = ((lv_val_v3_7) | (((PHY_PAD_TXSLEW_CTRL_N_SG2042) & (PHY_PAD_TXSLEW_CTRL_N_MASK) ))); int64_t lv_val_v5_9 = ((lv_val_v4_8) | (((PHY_PAD_WEAKPULL_PULLUP) & (PHY_PAD_WEAKPULL_MASK) ))); int64_t lv_val_v6_10 = ((lv_val_v5_9) | (PHY_PAD_RXSEL_1V8));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_val_v7_11 = (((PHY_PAD_TXSLEW_CTRL_N_SG2042) & (PHY_PAD_TXSLEW_CTRL_P_MASK) )); int64_t lv_val_v8_12 = ((lv_val_v7_11) | (((PHY_PAD_TXSLEW_CTRL_N_SG2042) & (PHY_PAD_TXSLEW_CTRL_N_MASK) )));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if ((in_host__mmc__caps2 & lv_emmc_caps_v0_0) == lv_emmc_caps_v0_0) {int64_t lv_val_v9_13 = (((PHY_PAD_TXSLEW_CTRL_N_SG2042) & (PHY_PAD_TXSLEW_CTRL_P_MASK) )); int64_t lv_val_v10_14 = ((lv_val_v9_13) | (((PHY_PAD_TXSLEW_CTRL_N_SG2042) & (PHY_PAD_TXSLEW_CTRL_N_MASK) ))); int64_t lv_val_v11_15 = ((lv_val_v10_14) | (PHY_PAD_RXSEL_1V8));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
