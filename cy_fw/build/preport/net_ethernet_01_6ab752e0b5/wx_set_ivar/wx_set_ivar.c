#include <stdint.h>
#define WX_PX_IVAR_ALLOC_VAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t wx__flags;
  int64_t wx;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_wx_set_ivar;
St_wx_set_ivar wx_set_ivar(St_wx_set_ivar s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_wx__flags, int64_t in_wx, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t direction, int64_t queue, int64_t msix_vector) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_ivar_v0_0 = 0; int64_t lv_index_v0_1 = 0;  if (direction == -1) { if (in_ext_ret_0) { msix_vector = 0;  } else { s.ret ^= (((in_ret)) ^ in_ret); } msix_vector |= WX_PX_IVAR_ALLOC_VAL;int64_t lv_index_v1_2 = (0); int64_t lv_ivar_v1_3 = (in_ext_ret_1); int64_t lv_ivar_v2_4 = ((lv_ivar_v1_3) & (~(0xFF << lv_index_v1_2))); int64_t lv_ivar_v3_5 = ((lv_ivar_v2_4) | ((msix_vector << lv_index_v1_2)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { msix_vector |= WX_PX_IVAR_ALLOC_VAL;int64_t lv_index_v2_6 = (((16 * (queue & 1)) + (8 * direction))); int64_t lv_ivar_v4_7 = (in_ext_ret_3); int64_t lv_ivar_v5_8 = ((lv_ivar_v4_7) & (~(0xFF << lv_index_v2_6))); int64_t lv_ivar_v6_9 = ((lv_ivar_v5_8) | ((msix_vector << lv_index_v2_6)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
