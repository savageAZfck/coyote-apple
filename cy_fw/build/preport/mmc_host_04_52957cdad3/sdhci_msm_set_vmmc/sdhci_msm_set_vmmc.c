#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mmc__supply;
  int64_t mmc;
  int64_t mmc__ios;
  int64_t ext_ret_0;
} St_sdhci_msm_set_vmmc;
St_sdhci_msm_set_vmmc sdhci_msm_set_vmmc(St_sdhci_msm_set_vmmc s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mmc__supply, int64_t in_mmc, int64_t in_mmc__ios, int64_t in_ext_ret_0, int64_t hpm) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (((in_mmc__supply.vmmc) < 0)) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((in_ext_ret_0)) ^ in_ret); }
  return s;
}
