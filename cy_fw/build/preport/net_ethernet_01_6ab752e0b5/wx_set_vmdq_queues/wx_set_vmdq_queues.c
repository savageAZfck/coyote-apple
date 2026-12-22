#include <stdint.h>
#define RING_F_RSS 0
#define RING_F_VMDQ 0
#define WX_RSS_2Q_MASK 0
#define WX_RSS_4Q_MASK 0
#define WX_RSS_DISABLED_MASK 0
#define WX_VMDQ_2Q_MASK 0
#define WX_VMDQ_4Q_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t wx__ring_feature;
  int64_t wx__flags;
  int64_t wx__queues_per_pool;
  int64_t wx__num_rx_pools;
  int64_t wx__num_rx_queues_per_pool;
  int64_t wx__num_rx_queues;
  int64_t wx__num_tx_queues;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_wx_set_vmdq_queues;
St_wx_set_vmdq_queues wx_set_vmdq_queues(St_wx_set_vmdq_queues s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_wx__ring_feature, int64_t in_wx__flags, int64_t in_wx__queues_per_pool, int64_t in_wx__num_rx_pools, int64_t in_wx__num_rx_queues_per_pool, int64_t in_wx__num_rx_queues, int64_t in_wx__num_tx_queues, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t vmdq_i = in_wx__ring_feature[RING_F_VMDQ].limit; int64_t rss_i = in_wx__ring_feature[RING_F_RSS].limit;int64_t lv_rss_m_v0_0 = WX_RSS_DISABLED_MASK; int64_t lv_vmdq_m_v0_1 = 0;  if (!in_ext_ret_0) { s.ret ^= (((0)) ^ in_ret); } else { vmdq_i += in_wx__ring_feature[RING_F_VMDQ].offset; if (in_ext_ret_1) { vmdq_i = in_ext_ret_2; if (vmdq_i > 32 || rss_i < 4) {int64_t lv_vmdq_m_v1_2 = (WX_VMDQ_2Q_MASK); int64_t lv_rss_m_v1_3 = (WX_RSS_2Q_MASK);  rss_i = in_ext_ret_3;  } else {int64_t lv_vmdq_m_v2_4 = (WX_VMDQ_4Q_MASK); int64_t lv_rss_m_v2_5 = (WX_RSS_4Q_MASK);  rss_i = 4;  } } else { vmdq_i = in_ext_ret_4; rss_i = 1;  } vmdq_i -= in_wx__ring_feature[RING_F_VMDQ].offset; in_wx__ring_feature[RING_F_VMDQ].indices = vmdq_i; in_wx__ring_feature[RING_F_VMDQ].mask = lv_vmdq_m_v2_4; in_wx__ring_feature[RING_F_RSS].indices = rss_i; in_wx__ring_feature[RING_F_RSS].mask = lv_rss_m_v2_5; s.wx__queues_per_pool ^= (((rss_i)) ^ in_wx__queues_per_pool); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.wx__num_rx_pools ^= (((vmdq_i)) ^ in_wx__num_rx_pools); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.wx__num_rx_queues_per_pool ^= (((rss_i)) ^ in_wx__num_rx_queues_per_pool); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.wx__num_rx_queues ^= (((vmdq_i * rss_i)) ^ in_wx__num_rx_queues); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.wx__num_tx_queues ^= (((vmdq_i * rss_i)) ^ in_wx__num_tx_queues); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((1)) ^ in_ret); }
  return s;
}
