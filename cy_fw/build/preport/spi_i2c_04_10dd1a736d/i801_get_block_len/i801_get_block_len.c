#include <stdint.h>
#define EPROTO 0
#define I2C_SMBUS_BLOCK_MAX 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv;
  int64_t priv__pci_dev;
  int64_t ext_ret_0;
  int64_t mmio_in_0;
} St_i801_get_block_len;
St_i801_get_block_len i801_get_block_len(St_i801_get_block_len s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv, int64_t in_priv__pci_dev, int64_t in_ext_ret_0, int64_t in_mmio_in_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_len_v0_0 = in_mmio_in_0;  if (lv_len_v0_0 < 1 || lv_len_v0_0 > I2C_SMBUS_BLOCK_MAX) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EPROTO)) ^ in_ret); } else { s.ret ^= (((lv_len_v0_0)) ^ in_ret); }
  return s;
}
