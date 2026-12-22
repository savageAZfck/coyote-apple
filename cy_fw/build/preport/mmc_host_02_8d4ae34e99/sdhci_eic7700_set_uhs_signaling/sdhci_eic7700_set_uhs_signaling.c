#include <stdint.h>
#define AT_CTRL_POST_CHANGE_DLY 0
#define AT_CTRL_POST_CHANGE_DLY_MASK 0
#define DLL_ERROR_STS 0
#define MMC_TIMING_MMC_HS400 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__clock;
  int64_t host__vendor_specific_area1;
  int64_t host__mmc;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_sdhci_eic7700_set_uhs_signaling;
St_sdhci_eic7700_set_uhs_signaling sdhci_eic7700_set_uhs_signaling(St_sdhci_eic7700_set_uhs_signaling s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__clock, int64_t in_host__vendor_specific_area1, int64_t in_host__mmc, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t timing) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_status_v0_0 = 0; int64_t lv_val_v0_1 = 0;  int64_t ret; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (timing == MMC_TIMING_MMC_HS400 && in_host__clock == 200000000) {int64_t lv_val_v1_2 = (in_ext_ret_0); int64_t lv_val_v2_3 = ((lv_val_v1_2) & (~(((AT_CTRL_POST_CHANGE_DLY) & (AT_CTRL_POST_CHANGE_DLY_MASK) )))); int64_t lv_val_v3_4 = ((lv_val_v2_3) | (((0x2) & (AT_CTRL_POST_CHANGE_DLY_MASK) )));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_1; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_status_v1_5 = (in_ext_ret_2);  if (lv_status_v1_5 & DLL_ERROR_STS) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
