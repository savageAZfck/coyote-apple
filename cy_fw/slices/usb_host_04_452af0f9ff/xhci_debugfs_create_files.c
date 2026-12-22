#include "xhci_debugfs_create_files_shim.h"
static void xhci_debugfs_create_files(struct xhci_hcd *xhci,
				      struct xhci_file_map *files,
				      size_t nentries, void *data,
				      struct dentry *parent,
				      const struct file_operations *fops)
{
	int			i;

	for (i = 0; i < nentries; i++)
		debugfs_create_file_aux(files[i].name, 0444, parent,
					data, &files[i], fops);
}