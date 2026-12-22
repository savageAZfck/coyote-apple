#include "nvme_exit_shim.h"
static void __exit nvme_exit(void)
{
	kfree(nvme_pci_quirk_list);
	pci_unregister_driver(&nvme_driver);
	flush_workqueue(nvme_wq);
}