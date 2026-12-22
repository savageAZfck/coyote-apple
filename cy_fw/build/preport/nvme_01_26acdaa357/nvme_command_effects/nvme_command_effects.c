#include <stdint.h>
#define NVME_CMD_EFFECTS_CSER_MASK 0
#define NVME_CMD_EFFECTS_CSE_MASK 0
#define NVME_CMD_EFFECTS_CSUPP 0
#define NVME_CMD_EFFECTS_LBCC 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ns;
  int64_t ns__head__effects__iocs;
  int64_t ctrl__device;
  int64_t ctrl__effects__acs;
} St_nvme_command_effects;
St_nvme_command_effects nvme_command_effects(St_nvme_command_effects s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ns, int64_t in_ns__head__effects__iocs, int64_t in_ctrl__device, int64_t in_ctrl__effects__acs, int64_t opcode) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_effects_v0_0 = 0;  if (in_ns) {int64_t lv_effects_v1_1 = ((in_ns__head__effects__iocs[opcode]));  if (lv_effects_v1_1 & ~(NVME_CMD_EFFECTS_CSUPP | NVME_CMD_EFFECTS_LBCC)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_effects_v2_2 = ((lv_effects_v1_1) & (~NVME_CMD_EFFECTS_CSE_MASK));   } else {int64_t lv_effects_v3_3 = ((in_ctrl__effects__acs[opcode]));  if (lv_effects_v3_3 & NVME_CMD_EFFECTS_CSER_MASK) {int64_t lv_effects_v4_4 = ((lv_effects_v3_3) & (~NVME_CMD_EFFECTS_CSE_MASK));   } else { s.ret ^= (((in_ret)) ^ in_ret); } } s.ret ^= (((lv_effects_v4_4)) ^ in_ret);
  return s;
}
