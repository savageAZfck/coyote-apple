#include <stdint.h>
#define I2C_MUX_GPIO_NO_IDLE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t i;
  int64_t id__driver_data;
  int64_t priv__adapter;
  int64_t mux_config__values;
  int64_t mux_config__n_values;
  int64_t priv__adapter__dev;
  int64_t mux_config__n_gpios;
  int64_t lookup__dev_id;
  int64_t lookup__table;
  int64_t mux_config__gpio_chip;
  int64_t mux_config__gpios;
  int64_t priv__mux_notifier_block;
  int64_t priv__mux_pdev;
  int64_t priv__lookup;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
} St_i801_add_mux;
St_i801_add_mux i801_add_mux(St_i801_add_mux s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_i, int64_t in_id__driver_data, int64_t in_priv__adapter, int64_t in_mux_config__values, int64_t in_mux_config__n_values, int64_t in_priv__adapter__dev, int64_t in_mux_config__n_gpios, int64_t in_lookup__dev_id, int64_t in_lookup__table, int64_t in_mux_config__gpio_chip, int64_t in_mux_config__gpios, int64_t in_priv__mux_notifier_block, int64_t in_priv__mux_pdev, int64_t in_priv__lookup, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; struct i2c_mux_gpio_platform_data gpio_data; ; ; int64_t in_i; id = in_ext_ret_0; if (!id) { s.ret ^= (((0)) ^ in_ret); } else { mux_config = in_id__driver_data; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); gpio_data.parent = in_priv__adapter.nr; gpio_data.values = in_mux_config__values; gpio_data.n_values = in_mux_config__n_values; gpio_data.idle = I2C_MUX_GPIO_NO_IDLE; lookup = in_ext_ret_2; if (!lookup) { s.ret ^= (((0)) ^ in_ret); } else { s.lookup__dev_id ^= ((("i2c-mux-gpio")) ^ in_lookup__dev_id); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); for(s.i ^= (((0)) ^ in_i); in_i < in_mux_config__n_gpios; in_i++)
		in_lookup__table[in_i] = in_ext_ret_3; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_priv__mux_notifier_block.notifier_call = i801_notifier_call; if (in_ext_ret_4) { s.ret ^= (((0)) ^ in_ret); } else { s.priv__mux_pdev ^= (((in_ext_ret_5)) ^ in_priv__mux_pdev); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_priv__mux_pdev) < 0)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.priv__lookup ^= (((lookup)) ^ in_priv__lookup); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } } } }
  return s;
}
