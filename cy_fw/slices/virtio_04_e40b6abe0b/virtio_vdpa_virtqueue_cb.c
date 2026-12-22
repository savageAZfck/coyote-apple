#include "virtio_vdpa_virtqueue_cb_shim.h"
static irqreturn_t virtio_vdpa_virtqueue_cb(void *private)
{
	struct virtqueue *vq = private;

	return vring_interrupt(0, vq);
}