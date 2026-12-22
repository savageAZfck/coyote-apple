#include <stdint.h>
#define AT_CTRL_POST_CHANGE_DLY 0
#define AT_CTRL_POST_CHANGE_DLY_MASK 0
#define AT_CTRL_PRE_CHANGE_DLY 0
#define AT_CTRL_PRE_CHANGE_DLY_MASK 0
#define AT_CTRL_TUNE_CLK_STOP_EN 0
#define PHY_SMPLDL_CNFG_EXTDLY_EN 0
#define PHY_SMPLDL_CNFG_INPSEL 0
#define PHY_SMPLDL_CNFG_INPSEL_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__vendor_specific_area1;
  int64_t ext_ret_0;
} St_sdhci_k230_config_phy_delay;
St_sdhci_k230_config_phy_delay sdhci_k230_config_phy_delay(St_sdhci_k230_config_phy_delay s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__vendor_specific_area1, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_val_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_val_v1_1 = (PHY_SMPLDL_CNFG_EXTDLY_EN); int64_t lv_val_v2_2 = ((lv_val_v1_1) | (((PHY_SMPLDL_CNFG_INPSEL) & (PHY_SMPLDL_CNFG_INPSEL_MASK) )));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_val_v3_3 = (in_ext_ret_0); int64_t lv_val_v4_4 = ((lv_val_v3_3) | (AT_CTRL_TUNE_CLK_STOP_EN)); int64_t lv_val_v5_5 = ((lv_val_v4_4) | (((AT_CTRL_PRE_CHANGE_DLY) & (AT_CTRL_PRE_CHANGE_DLY_MASK) ))); int64_t lv_val_v6_6 = ((lv_val_v5_5) | (((AT_CTRL_POST_CHANGE_DLY) & (AT_CTRL_POST_CHANGE_DLY_MASK) )));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
