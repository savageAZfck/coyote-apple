#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dbbuf_db;
  int64_t dbbuf_ei;
  int64_t ext_ret_0;
} St_nvme_dbbuf_update_and_check_event;
St_nvme_dbbuf_update_and_check_event nvme_dbbuf_update_and_check_event(St_nvme_dbbuf_update_and_check_event s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dbbuf_db, int64_t in_dbbuf_ei, int64_t in_ext_ret_0, int64_t value) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (in_dbbuf_db) {int64_t lv_old_value_v0_0 = 0; int64_t lv_event_idx_v0_1 = 0;  s.barrier_seq ^= (((in_barrier_seq + 1)) ^ in_barrier_seq);int64_t lv_old_value_v1_2 = ((*in_dbbuf_db));  *s.dbbuf_db ^= ((((value))) ^ in_dbbuf_db); s.barrier_seq ^= (((in_barrier_seq + 1)) ^ in_barrier_seq);int64_t lv_event_idx_v1_3 = ((*in_dbbuf_ei));  if (!in_ext_ret_0) { s.ret ^= (((0)) ^ in_ret); } else { s.ret ^= (((1)) ^ in_ret); } } else { s.ret ^= (((1)) ^ in_ret); }
  return s;
}
