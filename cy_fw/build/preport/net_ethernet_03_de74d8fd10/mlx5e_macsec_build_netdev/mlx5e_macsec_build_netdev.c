#include <stdint.h>
#define NETIF_F_HW_MACSEC 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv__mdev;
  int64_t priv__macsec_ops;
  int64_t priv__features;
  int64_t priv;
  int64_t ext_ret_0;
} St_mlx5e_macsec_build_netdev;
St_mlx5e_macsec_build_netdev mlx5e_macsec_build_netdev(St_mlx5e_macsec_build_netdev s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv__mdev, int64_t in_priv__macsec_ops, int64_t in_priv__features, int64_t in_priv, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (!in_ext_ret_0) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.priv__macsec_ops ^= (((&macsec_offload_ops)) ^ in_priv__macsec_ops); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.priv__features ^= ((((in_priv__features) | (NETIF_F_HW_MACSEC))) ^ in_priv__features); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
