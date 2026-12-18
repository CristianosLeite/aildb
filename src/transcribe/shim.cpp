// What the engine of speech calls of whisper.cpp, as functions of C
// that take and give numbers and pointers alone, so that no structure
// of whisper.cpp is laid out in Rust: its parameters are filled here,
// from its own defaults. No exception of C++ leaves a function: one
// that whisper.cpp throws, as when memory runs out, is caught here
// and returned as a failure, since it cannot pass through Rust.

#include "whisper.h"

extern "C" {

// Nothing is printed: the library returns its errors.
static void aildb_whisper_quiet(enum ggml_log_level, const char *, void *) {}

// A model loaded from its file, or null. `gpu` is whether it is
// computed on a graphics card, where the ggml of the executable has
// one.
void *aildb_whisper_open(const char *path, int gpu) {
    try {
        whisper_log_set(aildb_whisper_quiet, nullptr);
        whisper_context_params params = whisper_context_default_params();
        params.use_gpu = gpu != 0;
        return whisper_init_from_file_with_params(path, params);
    } catch (...) {
        return nullptr;
    }
}

// Whether the model was trained on more languages than English.
int aildb_whisper_multilingual(void *ctx) {
    return whisper_is_multilingual((whisper_context *)ctx);
}

// `n` samples of 16 kHz transcribed, 0 when it was done and -100
// for an exception. `language`
// is a code as `pt`, or `auto` for the one the model hears. The
// tokens that are no speech, as the name of a noise between
// brackets, are not written.
int aildb_whisper_run(void *ctx, const float *samples, int n, int threads,
                      const char *language) {
    try {
        whisper_full_params params = whisper_full_default_params(WHISPER_SAMPLING_GREEDY);
        params.n_threads = threads;
        params.language = language;
        params.translate = false;
        params.no_context = true;
        params.suppress_nst = true;
        params.print_progress = false;
        params.print_realtime = false;
        params.print_timestamps = false;
        params.print_special = false;
        return whisper_full((whisper_context *)ctx, params, samples, n);
    } catch (...) {
        return -100;
    }
}

// The segments of the last run: how many, and of each its text and
// its first and last time, in hundredths of a second.
int aildb_whisper_segments(void *ctx) {
    return whisper_full_n_segments((whisper_context *)ctx);
}

const char *aildb_whisper_text(void *ctx, int i) {
    return whisper_full_get_segment_text((whisper_context *)ctx, i);
}

long long aildb_whisper_start(void *ctx, int i) {
    return whisper_full_get_segment_t0((whisper_context *)ctx, i);
}

long long aildb_whisper_end(void *ctx, int i) {
    return whisper_full_get_segment_t1((whisper_context *)ctx, i);
}

void aildb_whisper_close(void *ctx) {
    try {
        whisper_free((whisper_context *)ctx);
    } catch (...) {
    }
}
}
