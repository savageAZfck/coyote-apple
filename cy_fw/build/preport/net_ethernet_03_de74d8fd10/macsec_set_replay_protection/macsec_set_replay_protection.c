#include <stdint.h>
#define EINVAL 0
#define MLX5_MACSEC_ASO_REPLAY_WIN_128BIT 0
#define MLX5_MACSEC_ASO_REPLAY_WIN_256BIT 0
#define MLX5_MACSEC_ASO_REPLAY_WIN_32BIT 0
#define MLX5_MACSEC_ASO_REPLAY_WIN_64BIT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t attrs__replay_protect;
  int64_t attrs__replay_window;
  int64_t aso_ctx;
} St_macsec_set_replay_protection;
St_macsec_set_replay_protection macsec_set_replay_protection(St_macsec_set_replay_protection s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_attrs__replay_protect, int64_t in_attrs__replay_window, int64_t in_aso_ctx) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_window_sz_v0_0 = 0;  if (!in_attrs__replay_protect) { s.ret ^= (((0)) ^ in_ret); } else { if (((in_attrs__replay_window) == (256))) {int64_t lv_window_sz_v1_1 = (MLX5_MACSEC_ASO_REPLAY_WIN_256BIT);   s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (((in_attrs__replay_window) == (128))) {int64_t lv_window_sz_v2_2 = (MLX5_MACSEC_ASO_REPLAY_WIN_128BIT);   s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (((in_attrs__replay_window) == (64))) {int64_t lv_window_sz_v3_3 = (MLX5_MACSEC_ASO_REPLAY_WIN_64BIT);   s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (((in_attrs__replay_window) == (32))) {int64_t lv_window_sz_v4_4 = (MLX5_MACSEC_ASO_REPLAY_WIN_32BIT);   s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.ret ^= (((-EINVAL)) ^ in_ret); } } } } }
  return s;
}
