#include <stdint.h>
#define ASO_CTRL_READ_EN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t aso_ctrl;
  int64_t aso_ctrl__va_l;
  int64_t macsec_aso__dma_addr;
  int64_t aso_ctrl__va_h;
  int64_t aso_ctrl__l_key;
  int64_t macsec_aso__mkey;
  int64_t param;
  int64_t aso_ctrl__data_mask_mode;
  int64_t param__data_mask_mode;
  int64_t aso_ctrl__condition_1_0_operand;
  int64_t param__condition_1_operand;
  int64_t param__condition_0_operand;
  int64_t aso_ctrl__condition_1_0_offset;
  int64_t param__condition_1_offset;
  int64_t param__condition_0_offset;
  int64_t aso_ctrl__data_offset_condition_operand;
  int64_t param__data_offset;
  int64_t param__condition_operand;
  int64_t aso_ctrl__condition_0_data;
  int64_t param__condition_0_data;
  int64_t aso_ctrl__condition_0_mask;
  int64_t param__condition_0_mask;
  int64_t aso_ctrl__condition_1_data;
  int64_t param__condition_1_data;
  int64_t aso_ctrl__condition_1_mask;
  int64_t param__condition_1_mask;
  int64_t aso_ctrl__bitwise_data;
  int64_t param__bitwise_data;
  int64_t aso_ctrl__data_mask;
  int64_t param__data_mask;
} St_macsec_aso_build_wqe_ctrl_seg;
St_macsec_aso_build_wqe_ctrl_seg macsec_aso_build_wqe_ctrl_seg(St_macsec_aso_build_wqe_ctrl_seg s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_aso_ctrl, int64_t in_aso_ctrl__va_l, int64_t in_macsec_aso__dma_addr, int64_t in_aso_ctrl__va_h, int64_t in_aso_ctrl__l_key, int64_t in_macsec_aso__mkey, int64_t in_param, int64_t in_aso_ctrl__data_mask_mode, int64_t in_param__data_mask_mode, int64_t in_aso_ctrl__condition_1_0_operand, int64_t in_param__condition_1_operand, int64_t in_param__condition_0_operand, int64_t in_aso_ctrl__condition_1_0_offset, int64_t in_param__condition_1_offset, int64_t in_param__condition_0_offset, int64_t in_aso_ctrl__data_offset_condition_operand, int64_t in_param__data_offset, int64_t in_param__condition_operand, int64_t in_aso_ctrl__condition_0_data, int64_t in_param__condition_0_data, int64_t in_aso_ctrl__condition_0_mask, int64_t in_param__condition_0_mask, int64_t in_aso_ctrl__condition_1_data, int64_t in_param__condition_1_data, int64_t in_aso_ctrl__condition_1_mask, int64_t in_param__condition_1_mask, int64_t in_aso_ctrl__bitwise_data, int64_t in_param__bitwise_data, int64_t in_aso_ctrl__data_mask, int64_t in_param__data_mask) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.aso_ctrl__va_l ^= ((((in_macsec_aso__dma_addr | ASO_CTRL_READ_EN))) ^ in_aso_ctrl__va_l); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__va_h ^= (((((int64_t)in_macsec_aso__dma_addr >> 32))) ^ in_aso_ctrl__va_h); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__l_key ^= ((((in_macsec_aso__mkey))) ^ in_aso_ctrl__l_key); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_param) { s.ret ^= (((0)) ^ in_ret); } else { s.aso_ctrl__data_mask_mode ^= (((in_param__data_mask_mode << 6)) ^ in_aso_ctrl__data_mask_mode); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__condition_1_0_operand ^= (((in_param__condition_1_operand |
						in_param__condition_0_operand << 4)) ^ in_aso_ctrl__condition_1_0_operand); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__condition_1_0_offset ^= (((in_param__condition_1_offset |
						in_param__condition_0_offset << 4)) ^ in_aso_ctrl__condition_1_0_offset); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__data_offset_condition_operand ^= (((in_param__data_offset |
						in_param__condition_operand << 6)) ^ in_aso_ctrl__data_offset_condition_operand); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__condition_0_data ^= ((((in_param__condition_0_data))) ^ in_aso_ctrl__condition_0_data); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__condition_0_mask ^= ((((in_param__condition_0_mask))) ^ in_aso_ctrl__condition_0_mask); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__condition_1_data ^= ((((in_param__condition_1_data))) ^ in_aso_ctrl__condition_1_data); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__condition_1_mask ^= ((((in_param__condition_1_mask))) ^ in_aso_ctrl__condition_1_mask); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__bitwise_data ^= ((((in_param__bitwise_data))) ^ in_aso_ctrl__bitwise_data); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.aso_ctrl__data_mask ^= ((((in_param__data_mask))) ^ in_aso_ctrl__data_mask); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  }
  return s;
}
