#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t netdev;
  int64_t netdev__users;
  int64_t netdev__eth;
  int64_t netdev__id;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_airoha_dev_stop;
St_airoha_dev_stop airoha_dev_stop(St_airoha_dev_stop s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_netdev, int64_t in_netdev__users, int64_t in_netdev__eth, int64_t in_netdev__id, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (--in_netdev__users) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { in_ext_ret_1;  } s.ret ^= (((0)) ^ in_ret);
  return s;
}
