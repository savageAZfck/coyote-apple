#include <stdint.h>
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vdev;
  int64_t vdev__version;
  int64_t vdev__dev;
  int64_t vdev__base;
  int64_t vdev__features;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t mmio_out_2;
  int64_t mmio_addr_2;
  int64_t mmio_out_3;
  int64_t mmio_addr_3;
} St_vm_finalize_features;
St_vm_finalize_features vm_finalize_features(St_vm_finalize_features s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vdev, int64_t in_vdev__version, int64_t in_vdev__dev, int64_t in_vdev__base, int64_t in_vdev__features, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_mmio_out_2, int64_t in_mmio_addr_2, int64_t in_mmio_out_3, int64_t in_mmio_addr_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_vdev__version == 2 &&
			!in_ext_ret_0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.mmio_out_0 ^= (((1)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_1 ^= ((((int64_t)(in_vdev__features >> 32))) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_2 ^= (((0)) ^ in_mmio_out_2); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_3 ^= ((((int64_t)in_vdev__features)) ^ in_mmio_out_3); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.ret ^= (((0)) ^ in_ret); }
  return s;
}
