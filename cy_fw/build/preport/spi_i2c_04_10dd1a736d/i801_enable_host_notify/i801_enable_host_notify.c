#include <stdint.h>
#define FEATURE_HOST_NOTIFY 0
#define SMBSLVCMD_HST_NTFY_INTREN 0
#define SMBSLVCMD_SMBALERT_DISABLE 0
#define SMBSLVSTS_HST_NTFY_STS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t adapter__features;
  int64_t adapter__original_slvcmd;
  int64_t adapter;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t ext_ret_1;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
} St_i801_enable_host_notify;
St_i801_enable_host_notify i801_enable_host_notify(St_i801_enable_host_notify s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_adapter__features, int64_t in_adapter__original_slvcmd, int64_t in_adapter, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_ext_ret_1, int64_t in_mmio_out_1, int64_t in_mmio_addr_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (!(in_adapter__features & FEATURE_HOST_NOTIFY)) { s.ret ^= (((0)) ^ in_ret); } else { s.mmio_out_0 ^= (((SMBSLVCMD_HST_NTFY_INTREN | SMBSLVCMD_SMBALERT_DISABLE |
	       in_adapter__original_slvcmd)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_1 ^= (((SMBSLVSTS_HST_NTFY_STS)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  }
  return s;
}
