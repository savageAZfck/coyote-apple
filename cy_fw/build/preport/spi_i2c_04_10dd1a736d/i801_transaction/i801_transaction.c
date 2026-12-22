#include <stdint.h>
#define ETIMEDOUT 0
#define FEATURE_IRQ 0
#define SMBHSTCNT_INTREN 0
#define SMBHSTCNT_START 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv__features;
  int64_t priv__done;
  int64_t priv;
  int64_t priv__adapter__timeout;
  int64_t priv__status;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t ext_ret_3;
} St_i801_transaction;
St_i801_transaction i801_transaction(St_i801_transaction s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv__features, int64_t in_priv__done, int64_t in_priv, int64_t in_priv__adapter__timeout, int64_t in_priv__status, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_ext_ret_3, int64_t xact) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_result_v0_0 = 0;  ; if (in_priv__features & FEATURE_IRQ) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_0 ^= (((xact | SMBHSTCNT_INTREN | SMBHSTCNT_START)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);int64_t lv_result_v1_1 = (in_ext_ret_1);  s.ret ^= (((lv_result_v1_1 ? in_priv__status : -ETIMEDOUT)) ^ in_ret); } else { s.mmio_out_1 ^= (((xact | SMBHSTCNT_START)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.ret ^= (((in_ext_ret_3)) ^ in_ret); }
  return s;
}
