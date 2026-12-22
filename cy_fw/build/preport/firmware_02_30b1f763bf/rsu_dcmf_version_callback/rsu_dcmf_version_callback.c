#include <stdint.h>
#define RSU_DCMF0_MASK 0
#define RSU_DCMF1_MASK 0
#define RSU_DCMF2_MASK 0
#define RSU_DCMF3_MASK 0
#define SVC_STATUS_OK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t data__status;
  int64_t client__dcmf_version;
  int64_t data;
  int64_t client__dev;
  int64_t client__completion;
} St_rsu_dcmf_version_callback;
St_rsu_dcmf_version_callback rsu_dcmf_version_callback(St_rsu_dcmf_version_callback s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_data__status, int64_t in_client__dcmf_version, int64_t in_data, int64_t in_client__dev, int64_t in_client__completion) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; if (in_data__status == (1 << (SVC_STATUS_OK))) { in_client__dcmf_version.dcmf0 = ((*in_data) & (RSU_DCMF0_MASK) ); in_client__dcmf_version.dcmf1 = ((*in_data) & (RSU_DCMF1_MASK) ); in_client__dcmf_version.dcmf2 = ((*in_data) & (RSU_DCMF2_MASK) ); in_client__dcmf_version.dcmf3 = ((*in_data) & (RSU_DCMF3_MASK) );  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
