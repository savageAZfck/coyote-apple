#include <stdint.h>
#define EAGAIN 0
#define EINVAL 0
#define MMC_SIGNAL_VOLTAGE_180 0
#define MMC_SIGNAL_VOLTAGE_330 0
#define SDHCI_CTRL_VDD_180 0
#define SDHCI_SIGNALING_180 0
#define SDHCI_SIGNALING_330 0
#define SDHCI_SPEC_300 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mmc__version;
  int64_t mmc;
  int64_t ios__signal_voltage;
  int64_t mmc__flags;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_sdhci_msm_start_signal_voltage_switch;
St_sdhci_msm_start_signal_voltage_switch sdhci_msm_start_signal_voltage_switch(St_sdhci_msm_start_signal_voltage_switch s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mmc__version, int64_t in_mmc, int64_t in_ios__signal_voltage, int64_t in_mmc__flags, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_ctrl_v0_0 = 0; int64_t lv_status_v0_1 = 0;  if (in_mmc__version < SDHCI_SPEC_300) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_ctrl_v1_2 = (in_ext_ret_0);  if (((in_ios__signal_voltage) == (MMC_SIGNAL_VOLTAGE_330))) { if (!(in_mmc__flags & SDHCI_SIGNALING_330)) { s.ret ^= (((-EINVAL)) ^ in_ret); } else {int64_t lv_ctrl_v2_3 = ((lv_ctrl_v1_2) & (~SDHCI_CTRL_VDD_180));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_status_v1_4 = (lv_ctrl_v2_3 & SDHCI_CTRL_VDD_180); int64_t lv_ctrl_v3_5 = (in_ext_ret_1);  if ((lv_ctrl_v3_5 & SDHCI_CTRL_VDD_180) == lv_status_v1_4) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EAGAIN)) ^ in_ret); } } } else { if (((in_ios__signal_voltage) == (MMC_SIGNAL_VOLTAGE_180))) { if (!(in_mmc__flags & SDHCI_SIGNALING_180)) { s.ret ^= (((-EINVAL)) ^ in_ret); } else {int64_t lv_ctrl_v4_6 = ((lv_ctrl_v3_5) | (SDHCI_CTRL_VDD_180));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_status_v2_7 = (lv_ctrl_v4_6 & SDHCI_CTRL_VDD_180); int64_t lv_ctrl_v5_8 = (in_ext_ret_1);  if ((lv_ctrl_v5_8 & SDHCI_CTRL_VDD_180) == lv_status_v2_7) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EAGAIN)) ^ in_ret); } } } else { s.ret ^= (((-EINVAL)) ^ in_ret); } } }
  return s;
}
