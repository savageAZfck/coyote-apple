#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t macsec;
  int64_t sa;
  int64_t netdev;
  int64_t macsec__mdev;
  int64_t sa__macsec_obj_id;
} St_mlx5e_macsec_cleanup_sa;
St_mlx5e_macsec_cleanup_sa mlx5e_macsec_cleanup_sa(St_mlx5e_macsec_cleanup_sa s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_macsec, int64_t in_sa, int64_t in_netdev, int64_t in_macsec__mdev, int64_t in_sa__macsec_obj_id, int64_t is_tx, int64_t fs_id) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
