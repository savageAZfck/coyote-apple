#include <stdint.h>
#define DWCMSHC_CARD_IS_EMMC 0
#define DWCMSHC_CTRL_HS400 0
#define FLAG_IO_FIXED_1V8 0
#define MMC_TIMING_MMC_DDR52 0
#define MMC_TIMING_MMC_HS 0
#define MMC_TIMING_MMC_HS200 0
#define MMC_TIMING_MMC_HS400 0
#define MMC_TIMING_UHS_DDR50 0
#define MMC_TIMING_UHS_SDR104 0
#define MMC_TIMING_UHS_SDR12 0
#define MMC_TIMING_UHS_SDR25 0
#define MMC_TIMING_UHS_SDR50 0
#define SDHCI_CTRL_UHS_DDR50 0
#define SDHCI_CTRL_UHS_MASK 0
#define SDHCI_CTRL_UHS_SDR104 0
#define SDHCI_CTRL_UHS_SDR12 0
#define SDHCI_CTRL_UHS_SDR25 0
#define SDHCI_CTRL_UHS_SDR50 0
#define SDHCI_CTRL_VDD_180 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__vendor_specific_area1;
  int64_t host__flags;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_dwcmshc_set_uhs_signaling;
St_dwcmshc_set_uhs_signaling dwcmshc_set_uhs_signaling(St_dwcmshc_set_uhs_signaling s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__vendor_specific_area1, int64_t in_host__flags, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t timing) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_ctrl_v0_0 = 0; int64_t lv_ctrl_2_v0_1 = 0; int64_t lv_ctrl_2_v1_2 = (in_ext_ret_0); int64_t lv_ctrl_2_v2_3 = ((lv_ctrl_2_v1_2) & (~SDHCI_CTRL_UHS_MASK));  if ((timing == MMC_TIMING_MMC_HS200) ||
	    (timing == MMC_TIMING_UHS_SDR104)) {int64_t lv_ctrl_2_v3_4 = ((lv_ctrl_2_v2_3) | (SDHCI_CTRL_UHS_SDR104));   } else { if (timing == MMC_TIMING_UHS_SDR12) {int64_t lv_ctrl_2_v4_5 = ((lv_ctrl_2_v3_4) | (SDHCI_CTRL_UHS_SDR12));   } else { if ((timing == MMC_TIMING_UHS_SDR25) ||
		 (timing == MMC_TIMING_MMC_HS)) {int64_t lv_ctrl_2_v5_6 = ((lv_ctrl_2_v4_5) | (SDHCI_CTRL_UHS_SDR25));   } else { if (timing == MMC_TIMING_UHS_SDR50) {int64_t lv_ctrl_2_v6_7 = ((lv_ctrl_2_v5_6) | (SDHCI_CTRL_UHS_SDR50));   } else { if ((timing == MMC_TIMING_UHS_DDR50) ||
		 (timing == MMC_TIMING_MMC_DDR52)) {int64_t lv_ctrl_2_v7_8 = ((lv_ctrl_2_v6_7) | (SDHCI_CTRL_UHS_DDR50));   } else { if (timing == MMC_TIMING_MMC_HS400) {int64_t lv_ctrl_v1_9 = (in_ext_ret_1); int64_t lv_ctrl_v2_10 = ((lv_ctrl_v1_9) | (DWCMSHC_CARD_IS_EMMC));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_ctrl_2_v8_11 = ((lv_ctrl_2_v7_8) | (DWCMSHC_CTRL_HS400));   } else { s.ret ^= (((in_ret)) ^ in_ret); } } } } } } if (in_host__flags & FLAG_IO_FIXED_1V8) {int64_t lv_ctrl_2_v9_12 = ((lv_ctrl_2_v8_11) | (SDHCI_CTRL_VDD_180));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
