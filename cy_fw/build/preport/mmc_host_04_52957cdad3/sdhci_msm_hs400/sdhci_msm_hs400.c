#include <stdint.h>
#define CORE_FREQ_100MHZ 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__clock;
  int64_t host__tuning_done;
  int64_t ios__enhanced_strobe;
  int64_t host__calibration_done;
  int64_t host;
  int64_t host__mmc;
  int64_t ext_ret_0;
} St_sdhci_msm_hs400;
St_sdhci_msm_hs400 sdhci_msm_hs400(St_sdhci_msm_hs400 s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__clock, int64_t in_host__tuning_done, int64_t in_ios__enhanced_strobe, int64_t in_host__calibration_done, int64_t in_host, int64_t in_host__mmc, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; int64_t ret; if (in_host__clock > CORE_FREQ_100MHZ &&
	    (in_host__tuning_done || in_ios__enhanced_strobe) &&
	    !in_host__calibration_done) { ret = in_ext_ret_0; if (!ret) { s.host__calibration_done ^= (((1)) ^ in_host__calibration_done);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
