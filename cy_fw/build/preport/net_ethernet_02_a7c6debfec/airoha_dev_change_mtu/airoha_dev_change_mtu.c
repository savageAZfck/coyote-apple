#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t netdev__mtu;
  int64_t netdev__users;
  int64_t netdev__eth;
  int64_t netdev;
} St_airoha_dev_change_mtu;
St_airoha_dev_change_mtu airoha_dev_change_mtu(St_airoha_dev_change_mtu s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_netdev__mtu, int64_t in_netdev__users, int64_t in_netdev__eth, int64_t in_netdev, int64_t mtu) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ((in_netdev__mtu) = (mtu)); if (in_netdev__users) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((0)) ^ in_ret);
  return s;
}
