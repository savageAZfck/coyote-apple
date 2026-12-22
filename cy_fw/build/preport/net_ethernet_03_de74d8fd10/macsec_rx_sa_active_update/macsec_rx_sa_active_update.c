#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t rx_sa__active;
  int64_t ctx;
  int64_t rx_sa;
  int64_t ctx__secy__netdev;
  int64_t fs_id;
  int64_t ext_ret_0;
} St_macsec_rx_sa_active_update;
St_macsec_rx_sa_active_update macsec_rx_sa_active_update(St_macsec_rx_sa_active_update s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_rx_sa__active, int64_t in_ctx, int64_t in_rx_sa, int64_t in_ctx__secy__netdev, int64_t in_fs_id, int64_t in_ext_ret_0, int64_t active) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_err_v0_0 = 0;  if (in_rx_sa__active == active) { s.ret ^= (((0)) ^ in_ret); } else { s.rx_sa__active ^= (((active)) ^ in_rx_sa__active); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!active) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_err_v1_1 = (in_ext_ret_0);  if (lv_err_v1_1) { s.rx_sa__active ^= (((0)) ^ in_rx_sa__active);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((lv_err_v1_1)) ^ in_ret); } }
  return s;
}
