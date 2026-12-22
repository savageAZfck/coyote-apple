#include <stdint.h>
#define DDR_CONFIG_POR_VAL 0
#define SDHCI_QUIRK2_BROKEN_64_BIT_DMA 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t pdev;
  int64_t host__ddr_config;
  int64_t host__dll_config;
  int64_t host__quirks2;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_sdhci_msm_get_of_property;
St_sdhci_msm_get_of_property sdhci_msm_get_of_property(St_sdhci_msm_get_of_property s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_pdev, int64_t in_host__ddr_config, int64_t in_host__dll_config, int64_t in_host__quirks2, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; if (in_ext_ret_0) { s.host__ddr_config ^= (((DDR_CONFIG_POR_VAL)) ^ in_host__ddr_config);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_ext_ret_1) { s.host__quirks2 ^= ((((in_host__quirks2) | (SDHCI_QUIRK2_BROKEN_64_BIT_DMA))) ^ in_host__quirks2);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
