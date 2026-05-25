static int add_and_double(int a, int b)
{
    return (a + b) * 2;
}

void _start(void)
{
    int result = add_and_double(3, 4);

    __asm__ volatile (
        "syscall"
        :
        : "a"(60), "D"(result)
        : "rcx", "r11", "memory"
    );
}
