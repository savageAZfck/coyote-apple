#include <stdint.h>
#define EAGAIN 0
#define EIO 0
#define ENXIO 0
#define ETIMEDOUT 0
#define SMBHSTCNT_KILL 0
#define SMBHSTSTS_BUS_ERR 0
#define SMBHSTSTS_DEV_ERR 0
#define SMBHSTSTS_FAILED 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv;
  int64_t priv__pci_dev;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t ext_ret_3;
} St_i801_check_post;
St_i801_check_post i801_check_post(St_i801_check_post s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv, int64_t in_priv__pci_dev, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_ext_ret_3, int64_t status) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_result_v0_0 = 0;  if ((status < 0)) { s.mmio_out_0 ^= (((SMBHSTCNT_KILL)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); status = in_ext_ret_1; s.mmio_out_1 ^= (((0)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); if (status < 0 || !(status & SMBHSTSTS_FAILED)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((-ETIMEDOUT)) ^ in_ret); } else { if (status & SMBHSTSTS_FAILED) {int64_t lv_result_v1_1 = (-EIO);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (status & SMBHSTSTS_DEV_ERR) {int64_t lv_result_v2_2 = (in_ext_ret_3);  if (lv_result_v2_2) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else {int64_t lv_result_v3_3 = (-ENXIO);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } else { s.ret ^= (((in_ret)) ^ in_ret); } if (status & SMBHSTSTS_BUS_ERR) {int64_t lv_result_v4_4 = (-EAGAIN);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((lv_result_v4_4)) ^ in_ret); }
  return s;
}
