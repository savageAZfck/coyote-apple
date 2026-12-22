#include "xhci_debugfs_create_bandwidth_shim.h"
static void xhci_debugfs_create_bandwidth(struct xhci_hcd *xhci,
					struct dentry *parent)
{
	parent = debugfs_create_dir("port_bandwidth", parent);

	xhci_debugfs_create_files(xhci, bw_context_files,
			  ARRAY_SIZE(bw_context_files),
			  xhci,
			  parent, &bw_fops);
}