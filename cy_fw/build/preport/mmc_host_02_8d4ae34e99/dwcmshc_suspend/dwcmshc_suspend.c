#include <stdint.h>
#define MMC_CAP2_CQE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev;
  int64_t dev__mmc__caps2;
  int64_t dev__mmc;
  int64_t dev__clk;
  int64_t dev__bus_clk;
  int64_t dev__num_other_clks;
  int64_t dev__other_clks;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_dwcmshc_suspend;
St_dwcmshc_suspend dwcmshc_suspend(St_dwcmshc_suspend s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev, int64_t in_dev__mmc__caps2, int64_t in_dev__mmc, int64_t in_dev__clk, int64_t in_dev__bus_clk, int64_t in_dev__num_other_clks, int64_t in_dev__other_clks, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; int64_t ret; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_dev__mmc__caps2 & MMC_CAP2_CQE) { ret = in_ext_ret_0; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { ret = in_ext_ret_1; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!((in_dev__bus_clk) < 0)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } } } else { ret = in_ext_ret_1; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!((in_dev__bus_clk) < 0)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } }
  return s;
}
