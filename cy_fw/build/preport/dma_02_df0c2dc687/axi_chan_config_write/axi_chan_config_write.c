#include <stdint.h>
#define CH_CFG2_H_HS_SEL_DST_POS 0
#define CH_CFG2_H_HS_SEL_SRC_POS 0
#define CH_CFG2_H_PRIORITY_POS 0
#define CH_CFG2_H_TT_FC_POS 0
#define CH_CFG2_L_DST_PER_POS 0
#define CH_CFG2_L_SRC_PER_POS 0
#define CH_CFG_H_DST_PER_POS 0
#define CH_CFG_H_HS_SEL_DST_POS 0
#define CH_CFG_H_HS_SEL_SRC_POS 0
#define CH_CFG_H_PRIORITY_POS 0
#define CH_CFG_H_SRC_PER_POS 0
#define CH_CFG_H_TT_FC_POS 0
#define CH_CFG_L_DST_MULTBLK_TYPE_POS 0
#define CH_CFG_L_SRC_MULTBLK_TYPE_POS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t config__dst_multblk_type;
  int64_t config__src_multblk_type;
  int64_t chan__chip__dw__hdata__reg_map_8_channels;
  int64_t chan__chip__dw__hdata__use_cfg2;
  int64_t config__tt_fc;
  int64_t config__hs_sel_src;
  int64_t config__hs_sel_dst;
  int64_t config__src_per;
  int64_t config__dst_per;
  int64_t config__prior;
  int64_t chan;
} St_axi_chan_config_write;
St_axi_chan_config_write axi_chan_config_write(St_axi_chan_config_write s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_config__dst_multblk_type, int64_t in_config__src_multblk_type, int64_t in_chan__chip__dw__hdata__reg_map_8_channels, int64_t in_chan__chip__dw__hdata__use_cfg2, int64_t in_config__tt_fc, int64_t in_config__hs_sel_src, int64_t in_config__hs_sel_dst, int64_t in_config__src_per, int64_t in_config__dst_per, int64_t in_config__prior, int64_t in_chan) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_cfg_lo_v0_0 = 0; int64_t lv_cfg_hi_v0_1 = 0; int64_t lv_cfg_lo_v1_2 = ((in_config__dst_multblk_type << CH_CFG_L_DST_MULTBLK_TYPE_POS |
		  in_config__src_multblk_type << CH_CFG_L_SRC_MULTBLK_TYPE_POS));  if (in_chan__chip__dw__hdata__reg_map_8_channels &&
	    !in_chan__chip__dw__hdata__use_cfg2) {int64_t lv_cfg_hi_v1_3 = (in_config__tt_fc << CH_CFG_H_TT_FC_POS |
			 in_config__hs_sel_src << CH_CFG_H_HS_SEL_SRC_POS |
			 in_config__hs_sel_dst << CH_CFG_H_HS_SEL_DST_POS |
			 in_config__src_per << CH_CFG_H_SRC_PER_POS |
			 in_config__dst_per << CH_CFG_H_DST_PER_POS |
			 in_config__prior << CH_CFG_H_PRIORITY_POS);   } else {int64_t lv_cfg_lo_v2_4 = ((lv_cfg_lo_v1_2) | (in_config__src_per << CH_CFG2_L_SRC_PER_POS |
			  in_config__dst_per << CH_CFG2_L_DST_PER_POS)); int64_t lv_cfg_hi_v2_5 = (in_config__tt_fc << CH_CFG2_H_TT_FC_POS |
			 in_config__hs_sel_src << CH_CFG2_H_HS_SEL_SRC_POS |
			 in_config__hs_sel_dst << CH_CFG2_H_HS_SEL_DST_POS |
			 in_config__prior << CH_CFG2_H_PRIORITY_POS);   } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
