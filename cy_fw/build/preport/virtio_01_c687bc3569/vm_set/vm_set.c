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
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t mmio_out_2;
  int64_t mmio_addr_2;
  int64_t mmio_out_3;
  int64_t mmio_addr_3;
  int64_t mmio_out_4;
  int64_t mmio_addr_4;
  int64_t mmio_out_5;
  int64_t mmio_addr_5;
} St_vm_set;
St_vm_set vm_set(St_vm_set s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vdev__version, int64_t in_buf, int64_t in_vdev, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_mmio_out_2, int64_t in_mmio_addr_2, int64_t in_mmio_out_3, int64_t in_mmio_addr_3, int64_t in_mmio_out_4, int64_t in_mmio_addr_4, int64_t in_mmio_out_5, int64_t in_mmio_addr_5, int64_t offset, int64_t len) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_b_v0_0 = 0; int64_t lv_w_v0_1 = 0; int64_t lv_l_v0_2 = 0;  if (in_vdev__version == 1) { ;int64_t lv_i_v0_3 = 0;  for(lv_i_v0_3 = 0; lv_i_v0_3 < len; lv_i_v0_3++)
			s.mmio_out_0 ^= (((in_buf[lv_i_v0_3])) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.ret ^= (((0)) ^ in_ret); } else { if (((len) == (1))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_1 ^= (((lv_b_v0_0)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } else { if (((len) == (2))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_2 ^= ((((lv_w_v0_1))) ^ in_mmio_out_2); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } else { if (((len) == (4))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_3 ^= ((((lv_l_v0_2))) ^ in_mmio_out_3); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } else { if (((len) == (8))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_4 ^= ((((lv_l_v0_2))) ^ in_mmio_out_4); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_5 ^= ((((lv_l_v0_2))) ^ in_mmio_out_5); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } } } }
  return s;
}
