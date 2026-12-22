#include <stdint.h>
#define MMC_TIMING_MMC_HS400 0
#define PHY_SDCLKDL_DC_HS400 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__delay_line;
  int64_t ext_ret_0;
} St_th1520_set_uhs_signaling;
St_th1520_set_uhs_signaling th1520_set_uhs_signaling(St_th1520_set_uhs_signaling s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__delay_line, int64_t in_ext_ret_0, int64_t timing) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (timing == MMC_TIMING_MMC_HS400) { s.host__delay_line ^= (((PHY_SDCLKDL_DC_HS400)) ^ in_host__delay_line);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else
		in_ext_ret_0; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
