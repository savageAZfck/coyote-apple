#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vdev__base;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_in_0;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t mmio_in_1;
} St_vm_get_features;
St_vm_get_features vm_get_features(St_vm_get_features s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vdev__base, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_in_0, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_mmio_in_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_features_v0_0 = 0;  s.mmio_out_0 ^= (((1)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);int64_t lv_features_v1_1 = (in_mmio_in_0); int64_t lv_features_v2_2 = ((lv_features_v1_1) << (32));  s.mmio_out_1 ^= (((0)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);int64_t lv_features_v3_3 = ((lv_features_v2_2) | (in_mmio_in_1));  s.ret ^= (((lv_features_v3_3)) ^ in_ret);
  return s;
}
