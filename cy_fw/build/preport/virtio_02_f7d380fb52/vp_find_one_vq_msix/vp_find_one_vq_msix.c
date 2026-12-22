#include <stdint.h>
#define VIRTIO_MSI_NO_VECTOR 0
#define VP_MSIX_CONFIG_VECTOR 0
#define VP_MSIX_VQ_VECTOR 0
#define VP_VQ_VECTOR_POLICY_EACH 0
#define VP_VQ_VECTOR_POLICY_SHARED 0
#define VP_VQ_VECTOR_POLICY_SHARED_SLOW 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t callback;
  int64_t allocated_vectors;
  int64_t vdev;
  int64_t name;
  int64_t p_info;
  int64_t vdev__msix_names;
  int64_t vdev__vdev;
  int64_t vdev__pci_dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_vp_find_one_vq_msix;
St_vp_find_one_vq_msix vp_find_one_vq_msix(St_vp_find_one_vq_msix s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_callback, int64_t in_allocated_vectors, int64_t in_vdev, int64_t in_name, int64_t in_p_info, int64_t in_vdev__msix_names, int64_t in_vdev__vdev, int64_t in_vdev__pci_dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t queue_idx, int64_t ctx, int64_t slow_path, int64_t vector_policy) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_msix_vec_v0_0 = 0; int64_t lv_err_v0_1 = 0;  if (!in_callback) {int64_t lv_msix_vec_v1_2 = (VIRTIO_MSI_NO_VECTOR);   } else { if (vector_policy == VP_VQ_VECTOR_POLICY_EACH ||
		 (vector_policy == VP_VQ_VECTOR_POLICY_SHARED_SLOW &&
		 !slow_path)) {int64_t lv_msix_vec_v2_3 = ((*in_allocated_vectors)++);   } else { if (vector_policy != VP_VQ_VECTOR_POLICY_EACH &&
		 slow_path) {int64_t lv_msix_vec_v3_4 = (VP_MSIX_CONFIG_VECTOR);   } else {int64_t lv_msix_vec_v4_5 = (VP_MSIX_VQ_VECTOR);   } } } vq = in_ext_ret_0; if (((vq) < 0)) { s.ret ^= (((vq)) ^ in_ret); } else { if (vector_policy == VP_VQ_VECTOR_POLICY_SHARED ||
	    lv_msix_vec_v4_5 == VIRTIO_MSI_NO_VECTOR ||
	    in_ext_ret_1) { s.ret ^= (((vq)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_err_v1_6 = (in_ext_ret_4);  if (lv_err_v1_6) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= ((((lv_err_v1_6))) ^ in_ret); } else { s.ret ^= (((vq)) ^ in_ret); } } }
  return s;
}
