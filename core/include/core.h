#ifndef CORE_H
#define CORE_H

#include <stdint.h>
#include <stdbool.h>

void core_init();
void core_connect(const char* ip);
void core_get_stats(uint32_t* rtt_ms, uint32_t* fps);

// Returns length of packet, 0 if none.
// out_buffer should be large enough (e.g., 65536)
uint32_t core_poll_frame(uint8_t* out_buffer, uint32_t max_len);

void core_send_mouse_move(float x, float y, uint8_t monitor_id);
void core_send_mouse_down(uint8_t button, uint8_t monitor_id);
void core_send_mouse_up(uint8_t button, uint8_t monitor_id);
void core_send_key_down(uint32_t keycode, uint8_t monitor_id);
void core_send_key_up(uint32_t keycode, uint8_t monitor_id);

#endif
