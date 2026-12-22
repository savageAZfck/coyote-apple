#include "xhci_debugfs_create_ports_shim.h"
static void xhci_debugfs_create_ports(struct xhci_hcd *xhci,
				      struct dentry *parent)
{
	char			port_name[8];
	struct xhci_port	*port;
	struct dentry		*dir;

	parent = debugfs_create_dir("ports", parent);

	for (int i = 0; i < xhci->max_ports; i++) {
		scnprintf(port_name, sizeof(port_name), "port%02d", i + 1);
		dir = debugfs_create_dir(port_name, parent);
		port = &xhci->hw_ports[i];
		debugfs_create_file("portsc", 0644, dir, port, &port_fops);
		debugfs_create_file("portli", 0444, dir, port, &portli_fops);
	}
}