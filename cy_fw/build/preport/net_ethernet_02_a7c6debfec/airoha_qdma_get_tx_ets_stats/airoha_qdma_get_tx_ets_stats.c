#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t netdev;
  int64_t netdev__cpu_tx_packets;
  int64_t netdev__fwd_tx_packets;
  int64_t opt__stats;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_airoha_qdma_get_tx_ets_stats;
St_airoha_qdma_get_tx_ets_stats airoha_qdma_get_tx_ets_stats(St_airoha_qdma_get_tx_ets_stats s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_netdev, int64_t in_netdev__cpu_tx_packets, int64_t in_netdev__fwd_tx_packets, int64_t in_opt__stats, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t channel) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_cpu_tx_packets_v0_0 = in_ext_ret_1; int64_t lv_fwd_tx_packets_v0_1 = in_ext_ret_3; int64_t lv_tx_packets_v0_2 = (lv_cpu_tx_packets_v0_0 - in_netdev__cpu_tx_packets) +
			 (lv_fwd_tx_packets_v0_1 - in_netdev__fwd_tx_packets);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.netdev__cpu_tx_packets ^= (((lv_cpu_tx_packets_v0_0)) ^ in_netdev__cpu_tx_packets); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.netdev__fwd_tx_packets ^= (((lv_fwd_tx_packets_v0_1)) ^ in_netdev__fwd_tx_packets); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
