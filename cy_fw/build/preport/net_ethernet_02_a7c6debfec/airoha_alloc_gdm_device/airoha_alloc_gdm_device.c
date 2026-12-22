#include <stdint.h>
#define AIROHA_GDM3_IDX 0
#define AIROHA_MAX_MTU 0
#define EINVAL 0
#define ENOMEM 0
#define EPROBE_DEFER 0
#define HZ 0
#define NETIF_F_HW_TC 0
#define NETIF_F_IPV6_CSUM 0
#define NETIF_F_IP_CSUM 0
#define NETIF_F_RXCSUM 0
#define NETIF_F_SG 0
#define NETIF_F_TSO 0
#define NETIF_F_TSO6 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t eth__dev;
  int64_t netdev__netdev_ops;
  int64_t netdev__ethtool_ops;
  int64_t netdev__max_mtu;
  int64_t netdev__watchdog_timeo;
  int64_t netdev__hw_features;
  int64_t netdev__features;
  int64_t netdev__vlan_features;
  int64_t np;
  int64_t netdev__dev_addr;
  int64_t eth;
  int64_t port__id;
  int64_t port__devs;
  int64_t netdev__dev;
  int64_t dev__stats;
  int64_t dev__port;
  int64_t port;
  int64_t dev__eth;
  int64_t dev__nbq;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
  int64_t ext_ret_6;
} St_airoha_alloc_gdm_device;
St_airoha_alloc_gdm_device airoha_alloc_gdm_device(St_airoha_alloc_gdm_device s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_eth__dev, int64_t in_netdev__netdev_ops, int64_t in_netdev__ethtool_ops, int64_t in_netdev__max_mtu, int64_t in_netdev__watchdog_timeo, int64_t in_netdev__hw_features, int64_t in_netdev__features, int64_t in_netdev__vlan_features, int64_t in_np, int64_t in_netdev__dev_addr, int64_t in_eth, int64_t in_port__id, int64_t in_port__devs, int64_t in_netdev__dev, int64_t in_dev__stats, int64_t in_dev__port, int64_t in_port, int64_t in_dev__eth, int64_t in_dev__nbq, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t nbq) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_index_v0_0 = 0; int64_t lv_err_v0_1 = 0;  netdev = in_ext_ret_0; if (!netdev) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.netdev__netdev_ops ^= (((&airoha_netdev_ops)) ^ in_netdev__netdev_ops); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.netdev__ethtool_ops ^= (((&airoha_ethtool_ops)) ^ in_netdev__ethtool_ops); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.netdev__max_mtu ^= (((AIROHA_MAX_MTU)) ^ in_netdev__max_mtu); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.netdev__watchdog_timeo ^= (((5 * HZ)) ^ in_netdev__watchdog_timeo); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.netdev__hw_features ^= (((NETIF_F_IP_CSUM | NETIF_F_RXCSUM | NETIF_F_TSO6 |
			      NETIF_F_IPV6_CSUM | NETIF_F_SG | NETIF_F_TSO |
			      NETIF_F_HW_TC)) ^ in_netdev__hw_features); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.netdev__features ^= ((((in_netdev__features) | (in_netdev__hw_features))) ^ in_netdev__features); s.netdev__vlan_features ^= (((in_netdev__hw_features)) ^ in_netdev__vlan_features); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_err_v1_2 = (in_ext_ret_1);  if (lv_err_v1_2) { s.ret ^= (((lv_err_v1_2)) ^ in_ret); } else {int64_t lv_err_v2_3 = (in_ext_ret_2);  if (lv_err_v2_3) { if (lv_err_v2_3 == -EPROBE_DEFER) { s.ret ^= (((lv_err_v2_3)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_index_v1_4 = (nbq);  if (lv_index_v1_4 && in_ext_ret_3 && in_port__id == AIROHA_GDM3_IDX) {int64_t lv_index_v2_5 = ((lv_index_v1_4) - (4));   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (lv_index_v2_5 >= in_ext_ret_4 || in_port__devs[lv_index_v2_5]) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { in_netdev__dev.of_node = in_ext_ret_5; dev = in_ext_ret_6; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dev__port ^= (((in_port)) ^ in_dev__port); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dev__eth ^= (((in_eth)) ^ in_dev__eth); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dev__nbq ^= (((nbq)) ^ in_dev__nbq); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); in_port__devs[lv_index_v2_5] = dev; s.ret ^= (((0)) ^ in_ret); } } } else {int64_t lv_index_v3_6 = (nbq);  if (lv_index_v3_6 && in_ext_ret_3 && in_port__id == AIROHA_GDM3_IDX) {int64_t lv_index_v4_7 = ((lv_index_v3_6) - (4));   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (lv_index_v4_7 >= in_ext_ret_4 || in_port__devs[lv_index_v4_7]) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { in_netdev__dev.of_node = in_ext_ret_5; dev = in_ext_ret_6; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dev__port ^= (((in_port)) ^ in_dev__port); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dev__eth ^= (((in_eth)) ^ in_dev__eth); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dev__nbq ^= (((nbq)) ^ in_dev__nbq); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); in_port__devs[lv_index_v4_7] = dev; s.ret ^= (((0)) ^ in_ret); } } } }
  return s;
}
