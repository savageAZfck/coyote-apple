#include "quirks_param_set_shim.h"
static int quirks_param_set(const char *value, const struct kernel_param *kp)
{
	int count, err, i;
	struct quirk_entry *qlist;
	char *field, *val, *sep_ptr;

	err = param_set_copystring(value, kp);
	if (err)
		return err;

	val = kstrdup(value, GFP_KERNEL);
	if (!val)
		return -ENOMEM;

	if (!*val)
		goto out_free_val;

	count = 1;
	for (i = 0; val[i]; i++) {
		if (val[i] == '-')
			count++;
	}

	qlist = kcalloc(count, sizeof(*qlist), GFP_KERNEL);
	if (!qlist) {
		err = -ENOMEM;
		goto out_free_val;
	}

	i = 0;
	sep_ptr = val;
	while ((field = strsep(&sep_ptr, "-"))) {
		if (nvme_parse_quirk_entry(field, &qlist[i])) {
			pr_err("nvme: failed to parse quirk string %s\n",
				value);
			goto out_free_qlist;
		}

		i++;
	}

	kfree(nvme_pci_quirk_list);
	nvme_pci_quirk_count = count;
	nvme_pci_quirk_list  = qlist;
	goto out_free_val;

out_free_qlist:
	kfree(qlist);
out_free_val:
	kfree(val);
	return err;
}