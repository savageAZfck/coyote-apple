#include <stdint.h>
#define MACSEC_NUM_AN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t rx_sc__rx_sa;
  int64_t macsec;
  int64_t netdev;
  int64_t rx_sc__sc_xarray_element__fs_id;
  int64_t macsec__mdev;
  int64_t rx_sa__enc_key_id;
  int64_t rx_sc__rx_sc_list_element;
  int64_t macsec__sc_xarray;
  int64_t rx_sc__md_dst;
  int64_t rx_sc__sc_xarray_element;
  int64_t rx_sc;
} St_macsec_del_rxsc_ctx;
St_macsec_del_rxsc_ctx macsec_del_rxsc_ctx(St_macsec_del_rxsc_ctx s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_rx_sc__rx_sa, int64_t in_macsec, int64_t in_netdev, int64_t in_rx_sc__sc_xarray_element__fs_id, int64_t in_macsec__mdev, int64_t in_rx_sa__enc_key_id, int64_t in_rx_sc__rx_sc_list_element, int64_t in_macsec__sc_xarray, int64_t in_rx_sc__md_dst, int64_t in_rx_sc__sc_xarray_element, int64_t in_rx_sc) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_i_v0_0 = 0;  for(lv_i_v0_0 = 0; lv_i_v0_0 < MACSEC_NUM_AN; ++lv_i_v0_0) {
		rx_sa = in_rx_sc__rx_sa[lv_i_v0_0];
		if(!rx_sa)
			continue;

		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);

		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		in_rx_sc__rx_sa[lv_i_v0_0] = 0;
	} s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
