#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vdev__base;
  int64_t region__len;
  int64_t region__addr;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_in_0;
  int64_t mmio_in_1;
  int64_t mmio_in_2;
  int64_t mmio_in_3;
} St_vm_get_shm_region;
St_vm_get_shm_region vm_get_shm_region(St_vm_get_shm_region s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vdev__base, int64_t in_region__len, int64_t in_region__addr, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_in_0, int64_t in_mmio_in_1, int64_t in_mmio_in_2, int64_t in_mmio_in_3, int64_t id) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_len_v0_0 = 0; int64_t lv_addr_v0_1 = 0;  s.mmio_out_0 ^= (((id)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);int64_t lv_len_v1_2 = ((int64_t) in_mmio_in_0); int64_t lv_len_v2_3 = ((lv_len_v1_2) | ((int64_t) in_mmio_in_1 << 32));  s.region__len ^= (((lv_len_v2_3)) ^ in_region__len); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (lv_len_v2_3 == ~(int64_t)0) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_addr_v1_4 = ((int64_t) in_mmio_in_2); int64_t lv_addr_v2_5 = ((lv_addr_v1_4) | ((int64_t) in_mmio_in_3 << 32));  s.region__addr ^= (((lv_addr_v2_5)) ^ in_region__addr); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((1)) ^ in_ret); }
  return s;
}
