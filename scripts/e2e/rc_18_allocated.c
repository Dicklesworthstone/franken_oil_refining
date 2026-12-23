/* Counts the bytes that a program asks the C library for, and answers when the program looks up the environment variable
 * FORL_ALLOCATED_BYTES. The workspace forbids unsafe code, so its own programs cannot count this (RC-18.4). A buffer that
 * grows counts with its whole new size, because growing can mean copying it.
 *
 *   cc -O2 -shared -fPIC -o rc_18_allocated.so rc_18_allocated.c
 *   LD_PRELOAD=$PWD/rc_18_allocated.so provisional_endurance months random 1 360
 *
 * For Linux with glibc. */
#include <errno.h>
#include <stdatomic.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

extern char **environ;
extern void *__libc_malloc(size_t);
extern void *__libc_calloc(size_t, size_t);
extern void *__libc_realloc(void *, size_t);
extern void *__libc_memalign(size_t, size_t);

static atomic_ullong asked;

void *malloc(size_t size) {
    atomic_fetch_add_explicit(&asked, size, memory_order_relaxed);
    return __libc_malloc(size);
}

void *calloc(size_t count, size_t size) {
    atomic_fetch_add_explicit(&asked, count * size, memory_order_relaxed);
    return __libc_calloc(count, size);
}

void *realloc(void *old, size_t size) {
    atomic_fetch_add_explicit(&asked, size, memory_order_relaxed);
    return __libc_realloc(old, size);
}

void *aligned_alloc(size_t alignment, size_t size) {
    atomic_fetch_add_explicit(&asked, size, memory_order_relaxed);
    return __libc_memalign(alignment, size);
}

int posix_memalign(void **out, size_t alignment, size_t size) {
    void *found = aligned_alloc(alignment, size);
    if (!found)
        return ENOMEM;
    *out = found;
    return 0;
}

char *getenv(const char *name) {
    static _Thread_local char text[24];
    if (strcmp(name, "FORL_ALLOCATED_BYTES") == 0) {
        snprintf(text, sizeof text, "%llu", atomic_load_explicit(&asked, memory_order_relaxed));
        return text;
    }
    size_t length = strlen(name);
    for (char **entry = environ; entry && *entry; entry++)
        if (strncmp(*entry, name, length) == 0 && (*entry)[length] == '=')
            return *entry + length + 1;
    return NULL;
}
