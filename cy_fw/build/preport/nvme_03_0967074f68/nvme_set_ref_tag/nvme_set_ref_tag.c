#include <stdint.h>
#define NVME_NS_DPS_PI_TYPE1 0
#define NVME_NS_DPS_PI_TYPE2 0
#define NVME_NVM_NS_16B_GUARD 0
#define NVME_NVM_NS_64B_GUARD 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ns__head__pi_type;
  int64_t ns__head__guard_type;
  int64_t cmnd__rw;
  int64_t req;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_set_ref_tag;
St_nvme_set_ref_tag nvme_set_ref_tag(St_nvme_set_ref_tag s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ns__head__pi_type, int64_t in_ns__head__guard_type, int64_t in_cmnd__rw, int64_t in_req, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_upper_v0_0 = 0; int64_t lv_lower_v0_1 = 0; int64_t lv_ref48_v0_2 = 0;  if (((in_ns__head__pi_type) == (NVME_NS_DPS_PI_TYPE1))) { s.ret ^= (((in_ret)) ^ in_ret);  if (((in_ns__head__guard_type) == (NVME_NVM_NS_16B_GUARD))) { in_cmnd__rw.reftag = (in_ext_ret_0);  } else { if (((in_ns__head__guard_type) == (NVME_NVM_NS_64B_GUARD))) {int64_t lv_ref48_v1_3 = (in_ext_ret_1); int64_t lv_lower_v1_4 = (((lv_ref48_v1_3) & 0xffffffff)); int64_t lv_upper_v1_5 = (((lv_ref48_v1_3) >> 32));  in_cmnd__rw.reftag = (lv_lower_v1_4); in_cmnd__rw.cdw3 = (lv_upper_v1_5);  } else { s.ret ^= (((in_ret)) ^ in_ret);  } } } else { if (((in_ns__head__pi_type) == (NVME_NS_DPS_PI_TYPE2))) { s.ret ^= (((in_ret)) ^ in_ret);  if (((in_ns__head__guard_type) == (NVME_NVM_NS_16B_GUARD))) { in_cmnd__rw.reftag = (in_ext_ret_0);  } else { if (((in_ns__head__guard_type) == (NVME_NVM_NS_64B_GUARD))) {int64_t lv_ref48_v2_6 = (in_ext_ret_1); int64_t lv_lower_v2_7 = (((lv_ref48_v2_6) & 0xffffffff)); int64_t lv_upper_v2_8 = (((lv_ref48_v2_6) >> 32));  in_cmnd__rw.reftag = (lv_lower_v2_7); in_cmnd__rw.cdw3 = (lv_upper_v2_8);  } else { s.ret ^= (((in_ret)) ^ in_ret);  } } } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
