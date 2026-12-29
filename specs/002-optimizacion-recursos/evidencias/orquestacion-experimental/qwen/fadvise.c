#define _GNU_SOURCE
#define _POSIX_C_SOURCE 200112L
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
int main(int argc, char **argv) {
    if (argc != 2) return 64;
    int fd = open(argv[1], O_RDONLY | O_CLOEXEC | O_NOFOLLOW);
    if (fd < 0) { perror("open"); return 1; }
    struct stat st;
    if (fstat(fd, &st) || !S_ISREG(st.st_mode)) { perror("fstat/nonregular"); close(fd); return 1; }
    printf("path=%s dev=%llu inode=%llu size=%lld blocks=%lld mode=%o\n", argv[1],
        (unsigned long long)st.st_dev, (unsigned long long)st.st_ino,
        (long long)st.st_size, (long long)st.st_blocks, st.st_mode & 07777);
    int rc = posix_fadvise(fd, 0, 0, POSIX_FADV_DONTNEED);
    printf("posix_fadvise=POSIX_FADV_DONTNEED rc=%d message=%s\n", rc, rc ? strerror(rc) : "success");
    close(fd);
    return rc ? 1 : 0;
}
