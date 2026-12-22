#include <stdint.h>
#define NVME_ID_NS_NVM_QPIFS 0
#define NVME_NVM_NS_16B_GUARD 0
#define NVME_NVM_NS_64B_GUARD 0
#define NVME_NVM_NS_QTYPE_GUARD 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t nvm__elbaf;
  int64_t id__flbas;
  int64_t nvm__pic;
  int64_t head__guard_type;
  int64_t head__pi_size;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_nvme_configure_pi_elbas;
St_nvme_configure_pi_elbas nvme_configure_pi_elbas(St_nvme_configure_pi_elbas s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_nvm__elbaf, int64_t in_id__flbas, int64_t in_nvm__pic, int64_t in_head__guard_type, int64_t in_head__pi_size, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t elbaf = (in_nvm__elbaf[in_ext_ret_0]);int64_t lv_guard_type_v0_0 = 0;  if (in_ext_ret_1) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_guard_type_v1_1 = (in_ext_ret_2);  if ((in_nvm__pic & NVME_ID_NS_NVM_QPIFS) &&
	     lv_guard_type_v1_1 == NVME_NVM_NS_QTYPE_GUARD) {int64_t lv_guard_type_v2_2 = (in_ext_ret_3);   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.head__guard_type ^= (((lv_guard_type_v2_2)) ^ in_head__guard_type); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_head__guard_type) == (NVME_NVM_NS_64B_GUARD))) { s.head__pi_size ^= (((sizeof(struct crc64_pi_tuple))) ^ in_head__pi_size); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { if (((in_head__guard_type) == (NVME_NVM_NS_16B_GUARD))) { s.head__pi_size ^= (((sizeof(struct t10_pi_tuple))) ^ in_head__pi_size); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret);  } } }
  return s;
}
