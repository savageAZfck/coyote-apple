#include <stdint.h>
#define MLX5_ACCEL_MACSEC_ACTION_DECRYPT 0
#define MLX5_ACCEL_MACSEC_ACTION_ENCRYPT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t sa__macsec_rule;
  int64_t macsec__mdev__macsec_fs;
  int64_t netdev;
} St_mlx5e_macsec_cleanup_sa_fs;
St_mlx5e_macsec_cleanup_sa_fs mlx5e_macsec_cleanup_sa_fs(St_mlx5e_macsec_cleanup_sa_fs s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_sa__macsec_rule, int64_t in_macsec__mdev__macsec_fs, int64_t in_netdev, int64_t is_tx, int64_t fs_id) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_action_v0_0 = (is_tx) ?  MLX5_ACCEL_MACSEC_ACTION_ENCRYPT :
				 MLX5_ACCEL_MACSEC_ACTION_DECRYPT;  if (!in_sa__macsec_rule) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.sa__macsec_rule ^= (((0)) ^ in_sa__macsec_rule); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  }
  return s;
}
