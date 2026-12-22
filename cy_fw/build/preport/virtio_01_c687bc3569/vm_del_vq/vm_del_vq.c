#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vq__index;
  int64_t vq__base;
  int64_t vq__version;
  int64_t vq;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t mmio_out_2;
  int64_t mmio_addr_2;
} St_vm_del_vq;
St_vm_del_vq vm_del_vq(St_vm_del_vq s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vq__index, int64_t in_vq__base, int64_t in_vq__version, int64_t in_vq, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_mmio_out_2, int64_t in_mmio_addr_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_index_v0_0 = in_vq__index;  s.mmio_out_0 ^= (((lv_index_v0_0)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); if (in_vq__version == 1) { s.mmio_out_1 ^= (((0)) ^ in_mmio_out_1);  } else { s.mmio_out_2 ^= (((0)) ^ in_mmio_out_2); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
