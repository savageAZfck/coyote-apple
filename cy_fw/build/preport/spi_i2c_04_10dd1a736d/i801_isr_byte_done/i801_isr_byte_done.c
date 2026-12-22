#include <stdint.h>
#define I2C_SMBUS_BLOCK_MAX 0
#define SMBHSTCNT_LAST_BYTE 0
#define SMBUS_LEN_SENTINEL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv__is_read;
  int64_t priv__len;
  int64_t priv;
  int64_t priv__data;
  int64_t priv__count;
  int64_t priv__pci_dev;
  int64_t priv__cmd;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t mmio_in_0;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t ext_ret_4;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
} St_i801_isr_byte_done;
St_i801_isr_byte_done i801_isr_byte_done(St_i801_isr_byte_done s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv__is_read, int64_t in_priv__len, int64_t in_priv, int64_t in_priv__data, int64_t in_priv__count, int64_t in_priv__pci_dev, int64_t in_priv__cmd, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_mmio_in_0, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_ext_ret_4, int64_t in_mmio_out_1, int64_t in_mmio_addr_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (in_priv__is_read) { if (in_priv__len == SMBUS_LEN_SENTINEL) { s.priv__len ^= (((in_ext_ret_0)) ^ in_priv__len); if (in_priv__len < 0) { s.priv__len ^= (((I2C_SMBUS_BLOCK_MAX)) ^ in_priv__len);  } else { s.ret ^= (((in_ret)) ^ in_ret); } in_priv__data[-1] = in_priv__len;  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_priv__count < in_priv__len) { in_priv__data[in_priv__count++] = in_mmio_in_0;  } else { in_ext_ret_2;  } if (in_priv__count == in_priv__len - 1) { s.mmio_out_0 ^= (((in_priv__cmd | SMBHSTCNT_LAST_BYTE)) ^ in_mmio_out_0);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { if (in_priv__count < in_priv__len - 1) { s.mmio_out_1 ^= (((in_priv__data[++in_priv__count])) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } }
  return s;
}
