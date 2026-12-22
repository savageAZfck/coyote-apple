#include <stdint.h>
#define ICE_HCI_PARAM_CCI 0
#define ICE_HCI_PARAM_CE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mrq__crypto_ctx;
  int64_t host__non_cqe_ice_init_done;
  int64_t host;
  int64_t mrq__crypto_key_slot;
  int64_t mrq__crypto_ctx__bc_dun;
} St_sdhci_msm_ice_cfg;
St_sdhci_msm_ice_cfg sdhci_msm_ice_cfg(St_sdhci_msm_ice_cfg s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mrq__crypto_ctx, int64_t in_host__non_cqe_ice_init_done, int64_t in_host, int64_t in_mrq__crypto_key_slot, int64_t in_mrq__crypto_ctx__bc_dun) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; ;int64_t lv_crypto_params_v0_0 = 0; int64_t lv_key_index_v0_1 = 0;  if (in_mrq__crypto_ctx) { if (!in_host__non_cqe_ice_init_done) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.host__non_cqe_ice_init_done ^= (((1)) ^ in_host__non_cqe_ice_init_done); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_key_index_v1_2 = (in_mrq__crypto_key_slot); int64_t lv_crypto_params_v1_3 = (((1) & (ICE_HCI_PARAM_CE) ) |
				((lv_key_index_v1_2) & (ICE_HCI_PARAM_CCI) ));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } s.barrier_seq ^= (((in_barrier_seq + 1)) ^ in_barrier_seq); 
  return s;
}
