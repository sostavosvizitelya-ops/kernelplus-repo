// Minimal kernel module — a template for kernel-driver-example.
// Build: make -C /lib/modules/$(uname -r)/build M=$PWD modules
#include <linux/module.h>
#include <linux/kernel.h>

static int __init example_init(void)
{
    pr_info("kplus-example: loaded\n");
    return 0;
}

static void __exit example_exit(void)
{
    pr_info("kplus-example: unloaded\n");
}

module_init(example_init);
module_exit(example_exit);

MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("KernelPlus example driver");
