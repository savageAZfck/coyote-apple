#include <stdint.h>
#define ETH_FCS_LEN 0
#define ETH_HLEN 0
#define FE_PSE_PORT_PPE1 0
#define FE_PSE_PORT_PPE2 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t netdev__mtu;
  int64_t netdev;
  int64_t netdev__eth;
  int64_t netdev__id;
  int64_t netdev__users;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
  int64_t ext_ret_6;
  int64_t ext_ret_7;
  int64_t ext_ret_8;
  int64_t ext_ret_9;
  int64_t ext_ret_10;
} St_airoha_dev_open;
St_airoha_dev_open airoha_dev_open(St_airoha_dev_open s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_netdev__mtu, int64_t in_netdev, int64_t in_netdev__eth, int64_t in_netdev__id, int64_t in_netdev__users, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9, int64_t in_ext_ret_10) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_err_v0_0 = 0; int64_t lv_len_v0_1 = ETH_HLEN + in_netdev__mtu + ETH_FCS_LEN;  ; ;int64_t lv_cur_len_v0_2 = 0; int64_t lv_pse_port_v0_3 = FE_PSE_PORT_PPE1;  ; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_err_v1_4 = (in_ext_ret_0);  if (lv_err_v1_4) { s.ret ^= (((lv_err_v1_4)) ^ in_ret); } else { if (in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { in_ext_ret_4;  }int64_t lv_cur_len_v1_5 = (in_ext_ret_6);  if (!in_netdev__users || lv_len_v0_1 > lv_cur_len_v1_5) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } in_netdev__users++; if (!in_ext_ret_8 &&
	    in_ext_ret_9) {int64_t lv_pse_port_v1_6 = (FE_PSE_PORT_PPE2);   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); }
  return s;
}
