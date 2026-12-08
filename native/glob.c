#include <glob.h>
#include <stddef.h>

void msh_glob(const char *pattern, void (*emit)(const char *, void *), void *context)
{
    glob_t matches = {0};

    if (glob(pattern, GLOB_ERR, NULL, &matches) == 0) {
        for (size_t index = 0; index < matches.gl_pathc; index++) {
            emit(matches.gl_pathv[index], context);
        }
    }

    globfree(&matches);
}
