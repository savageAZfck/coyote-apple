#include <stdint.h>
#define BLK_FEAT_ATOMIC_WRITES 0
#define NVME_NS_FEAT_ATOMICS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t id__nabo;
  int64_t id__nsfeat;
  int64_t id__nawupf;
  int64_t id__nabspf;
  int64_t ns__ctrl__awupf;
  int64_t ns__ctrl__device;
  int64_t lim__atomic_write_hw_max;
  int64_t lim__atomic_write_hw_boundary;
  int64_t lim__atomic_write_hw_unit_min;
  int64_t lim__atomic_write_hw_unit_max;
  int64_t lim__features;
  int64_t ext_ret_0;
} St_nvme_configure_atomic_write;
St_nvme_configure_atomic_write nvme_configure_atomic_write(St_nvme_configure_atomic_write s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_id__nabo, int64_t in_id__nsfeat, int64_t in_id__nawupf, int64_t in_id__nabspf, int64_t in_ns__ctrl__awupf, int64_t in_ns__ctrl__device, int64_t in_lim__atomic_write_hw_max, int64_t in_lim__atomic_write_hw_boundary, int64_t in_lim__atomic_write_hw_unit_min, int64_t in_lim__atomic_write_hw_unit_max, int64_t in_lim__features, int64_t in_ext_ret_0, int64_t bs) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_atomic_bs_v0_0 = 0; int64_t lv_boundary_v0_1 = 0;  if (in_id__nabo) { s.ret ^= (((bs)) ^ in_ret); } else { if ((in_id__nsfeat & NVME_NS_FEAT_ATOMICS) && in_id__nawupf) {int64_t lv_atomic_bs_v1_2 = ((1 + (in_id__nawupf)) * bs);  if (in_id__nabspf) {int64_t lv_boundary_v1_3 = (((in_id__nabspf) + 1) * bs);   } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { if (in_ns__ctrl__awupf) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_atomic_bs_v2_4 = (bs);   } s.lim__atomic_write_hw_max ^= (((lv_atomic_bs_v2_4)) ^ in_lim__atomic_write_hw_max); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.lim__atomic_write_hw_boundary ^= (((lv_boundary_v1_3)) ^ in_lim__atomic_write_hw_boundary); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.lim__atomic_write_hw_unit_min ^= (((bs)) ^ in_lim__atomic_write_hw_unit_min); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.lim__atomic_write_hw_unit_max ^= (((in_ext_ret_0)) ^ in_lim__atomic_write_hw_unit_max); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.lim__features ^= ((((in_lim__features) | (BLK_FEAT_ATOMIC_WRITES))) ^ in_lim__features); s.ret ^= (((lv_atomic_bs_v2_4)) ^ in_ret); }
  return s;
}
