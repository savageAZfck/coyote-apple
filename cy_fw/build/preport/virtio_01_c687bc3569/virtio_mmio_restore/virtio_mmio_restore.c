#include <stdint.h>
#define PAGE_SIZE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__version;
  int64_t dev__base;
  int64_t dev__vdev;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t ext_ret_0;
} St_virtio_mmio_restore;
St_virtio_mmio_restore virtio_mmio_restore(St_virtio_mmio_restore s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__version, int64_t in_dev__base, int64_t in_dev__vdev, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (in_dev__version == 1) { s.mmio_out_0 ^= (((PAGE_SIZE)) ^ in_mmio_out_0);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((in_ext_ret_0)) ^ in_ret);
  return s;
}
