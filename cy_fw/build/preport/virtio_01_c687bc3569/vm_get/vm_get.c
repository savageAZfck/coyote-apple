#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vdev__version;
  int64_t buf;
  int64_t vdev;
  int64_t mmio_in_0;
  int64_t mmio_in_1;
  int64_t mmio_in_2;
  int64_t mmio_in_3;
  int64_t mmio_in_4;
  int64_t mmio_in_5;
} St_vm_get;
St_vm_get vm_get(St_vm_get s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vdev__version, int64_t in_buf, int64_t in_vdev, int64_t in_mmio_in_0, int64_t in_mmio_in_1, int64_t in_mmio_in_2, int64_t in_mmio_in_3, int64_t in_mmio_in_4, int64_t in_mmio_in_5, int64_t offset, int64_t len) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_b_v0_0 = 0; int64_t lv_w_v0_1 = 0; int64_t lv_l_v0_2 = 0;  if (in_vdev__version == 1) { ;int64_t lv_i_v0_3 = 0;  for(lv_i_v0_3 = 0; lv_i_v0_3 < len; lv_i_v0_3++)
			in_buf[lv_i_v0_3] = in_mmio_in_0; s.ret ^= (((0)) ^ in_ret); } else { if (((len) == (1))) {int64_t lv_b_v1_4 = (in_mmio_in_1);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((len) == (2))) {int64_t lv_w_v1_5 = ((in_mmio_in_2));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((len) == (4))) {int64_t lv_l_v1_6 = ((in_mmio_in_3));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((len) == (8))) {int64_t lv_l_v2_7 = ((in_mmio_in_4));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_l_v3_8 = ((in_mmio_in_5));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } } } }
  return s;
}
