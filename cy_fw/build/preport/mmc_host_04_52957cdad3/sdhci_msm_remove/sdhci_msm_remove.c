#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t pdev__ioaddr;
  int64_t pdev;
  int64_t pdev__dev;
  int64_t pdev__bulk_clks;
  int64_t pdev__bus_clk;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_sdhci_msm_remove;
St_sdhci_msm_remove sdhci_msm_remove(St_sdhci_msm_remove s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_pdev__ioaddr, int64_t in_pdev, int64_t in_pdev__dev, int64_t in_pdev__bulk_clks, int64_t in_pdev__bus_clk, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_dead_v0_0 = (in_ext_ret_0 ==
		    0xffffffff);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!((in_pdev__bus_clk) < 0)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
