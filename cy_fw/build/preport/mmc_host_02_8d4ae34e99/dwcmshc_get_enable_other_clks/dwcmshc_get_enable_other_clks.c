#include <stdint.h>
#define DWCMSHC_MAX_OTHER_CLKS 0
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv__other_clks;
  int64_t clk_ids;
  int64_t dev;
  int64_t priv__num_other_clks;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_dwcmshc_get_enable_other_clks;
St_dwcmshc_get_enable_other_clks dwcmshc_get_enable_other_clks(St_dwcmshc_get_enable_other_clks s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv__other_clks, int64_t in_clk_ids, int64_t in_dev, int64_t in_priv__num_other_clks, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t num_clks) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_err_v0_0 = 0;  if (num_clks > DWCMSHC_MAX_OTHER_CLKS) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { for(int64_t i = 0; i < num_clks; i++)
		in_priv__other_clks[i].id = in_clk_ids[i];int64_t lv_err_v1_1 = (in_ext_ret_0);  if (lv_err_v1_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_err_v1_1)) ^ in_ret); } else {int64_t lv_err_v2_2 = (in_ext_ret_1);  if (lv_err_v2_2) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.priv__num_other_clks ^= (((num_clks)) ^ in_priv__num_other_clks); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((lv_err_v2_2)) ^ in_ret); } }
  return s;
}
