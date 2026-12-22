#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t macsec__mdev__macsec_fs;
  int64_t skb__u;
  int64_t eseg__flow_table_metadata;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_mlx5e_macsec_tx_build_eseg;
St_mlx5e_macsec_tx_build_eseg mlx5e_macsec_tx_build_eseg(St_mlx5e_macsec_tx_build_eseg s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_macsec__mdev__macsec_fs, int64_t in_skb__u, int64_t in_eseg__flow_table_metadata, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_fs_id_v0_0 = 0; int64_t lv_fs_id_v1_1 = (in_ext_ret_0);  if (!lv_fs_id_v1_1) { s.ret ^= (((0)) ^ in_ret); } else { s.eseg__flow_table_metadata ^= ((((in_ext_ret_1))) ^ in_eseg__flow_table_metadata); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  }
  return s;
}
