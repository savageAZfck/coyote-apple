#include <stdint.h>
#define NVME_QUIRK_IGNORE_DEV_SUBNQN 0
#define NVMF_NQN_SIZE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__quirks;
  int64_t id__subnqn;
  int64_t subsys__subnqn;
  int64_t ctrl__vs;
  int64_t ctrl__device;
  int64_t id__vid;
  int64_t id__ssvid;
  int64_t id__sn;
  int64_t id__mn;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_nvme_init_subnqn;
St_nvme_init_subnqn nvme_init_subnqn(St_nvme_init_subnqn s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__quirks, int64_t in_id__subnqn, int64_t in_subsys__subnqn, int64_t in_ctrl__vs, int64_t in_ctrl__device, int64_t in_id__vid, int64_t in_id__ssvid, int64_t in_id__sn, int64_t in_id__mn, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_nqnlen_v0_0 = 0; int64_t lv_off_v0_1 = 0;  if (!(in_ctrl__quirks & NVME_QUIRK_IGNORE_DEV_SUBNQN)) {int64_t lv_nqnlen_v1_2 = (in_ext_ret_0);  if (lv_nqnlen_v1_2 > 0 && lv_nqnlen_v1_2 < NVMF_NQN_SIZE) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (in_ctrl__vs >= in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_off_v1_3 = (in_ext_ret_2);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_off_v2_4 = ((lv_off_v1_3) + (sizeof(in_id__sn)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_off_v3_5 = ((lv_off_v2_4) + (sizeof(in_id__mn)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } else {int64_t lv_off_v4_6 = (in_ext_ret_2);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_off_v5_7 = ((lv_off_v4_6) + (sizeof(in_id__sn)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_off_v6_8 = ((lv_off_v5_7) + (sizeof(in_id__mn)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
