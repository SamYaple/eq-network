// A server on TAKP's transport library (github.com/solar984/rdp), set up as
// TAKP's world server sets it up, to test eq-network's Mac sessions against.
// usage: server <port> <seconds>; prints one line per connection at the end.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "rdplib.h"
#include "rdplib_constants.h"

#define MOST 8192
#define CLOSE_AS_WORLD UINT32_MAX
#define CLOSE_AS_ZONE (UINT32_MAX - 1u)

typedef struct
{
    rdplib_connection_t *c;
    uint32_t index;   // the client's own number, from its messages
    uint32_t next;    // the number the next message must carry
    uint32_t wrong;   // messages that came twice, or before an earlier one
    uint32_t sent;    // messages sent to the client
    uint32_t refused; // messages the library did not take
    uint32_t every;   // ms between messages to the client, 0 for none
    uint32_t size;
    uint64_t due;
    int over; // 0 open, 1 closed by the client, 2 lost, 3 closed by us
    uint32_t reason;
    rdplib_connection_counters_t n;
} client_t;

static client_t clients[MOST];

static uint64_t now_ms(void)
{
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (uint64_t)t.tv_sec * 1000u + (uint64_t)t.tv_nsec / 1000000u;
}

static uint32_t word(const uint8_t *at)
{
    uint32_t value;
    memcpy(&value, at, 4);
    return value;
}

static void say(client_t *k)
{
    uint8_t data[2048] = {0x34, 0x12};
    memcpy(data + 2, &k->sent, 4);
    memcpy(data + 6, &k->next, 4);
    uint32_t size = k->size < 10 ? 10 : k->size > sizeof(data) ? sizeof(data) : k->size;
    if (rdplib_connection_send(k->c, data, size, 1, RDPLIB_SEND_RELIABLE) == RDPLIB_OK)
        ++k->sent;
    else
        ++k->refused;
}

static void heard(client_t *k, const uint8_t *data, uint32_t size)
{
    if (size < 22)
        return;
    k->index = word(data + 2);
    if (word(data + 6) == k->next)
        ++k->next;
    else
        ++k->wrong;
    k->size = word(data + 14);
    k->every = word(data + 18);
    for (uint32_t i = word(data + 10); i > 0; --i)
        say(k);
    // Close right behind the last answer: as TAKP's world does behind the
    // zone's address, and its zone behind the answer to a camp.
    uint32_t linger = k->every == CLOSE_AS_WORLD ? 30000 : k->every == CLOSE_AS_ZONE ? 1000 : 0;
    if (linger)
    {
        k->every = 0;
        k->over = 3;
        rdplib_connection_begin_close(k->c, linger);
    }
}

int main(int argc, char **argv)
{
    if (argc != 3)
        return 2;
    rdplib_runtime_t *runtime = NULL;
    rdplib_endpoint_t *endpoint = NULL;
    rdplib_endpoint_options_t options;
    memset(&options, 0, sizeof(options));
    options.structure_size = sizeof(options);
    options.receive_socket_buffer_bytes = 4u * 1024u * 1024u;
    options.send_socket_buffer_bytes = 4u * 1024u * 1024u;
    if (rdplib_runtime_create(&runtime, 64u * 1024u * 1024u) != RDPLIB_OK)
        return 3;
    if (rdplib_endpoint_create_ex(runtime, &endpoint, (uint16_t)atoi(argv[1]), 4000, RDPLIB_USE_CRC, &options) != RDPLIB_OK)
        return 4;
    printf("ready\n");
    fflush(stdout);
    int count = 0;
    uint64_t end = now_ms() + (uint64_t)atoi(argv[2]) * 1000u;
    while (now_ms() < end)
    {
        rdplib_endpoint_process(endpoint, 2);
        rdplib_connection_t *c;
        while (count < MOST && (c = rdplib_endpoint_accept(endpoint)) != NULL)
        {
            rdplib_connection_enable_keepalive(c);
            rdplib_connection_set_data_rate(c, 400u * 1024u);
            rdplib_connection_set_send_buffer_size(c, 1024u * 1024u);
            clients[count].c = c;
            clients[count++].index = UINT32_MAX;
        }
        uint64_t now = now_ms();
        for (int i = 0; i < count; ++i)
        {
            client_t *k = &clients[i];
            rdplib_message_t *m;
            while (!k->over && (m = rdplib_connection_pop_message(k->c)) != NULL)
            {
                if (rdplib_message_is_disconnect(m))
                {
                    rdplib_disconnect_info_t why;
                    memset(&why, 0, sizeof(why));
                    rdplib_connection_get_disconnect_info(k->c, &why);
                    k->reason = why.reason;
                    k->over = 2;
                }
                else if (rdplib_message_has_fin(m))
                    k->over = 1;
                else
                    heard(k, rdplib_message_data(m), rdplib_message_size(m));
                rdplib_message_release(m);
                if (k->over && k->over != 3)
                    rdplib_connection_get_counters(k->c, &k->n);
            }
            if (k->over == 0 && k->every && now >= k->due)
            {
                say(k);
                k->due = now + k->every;
            }
        }
    }
    for (int i = 0; i < count; ++i)
    {
        client_t *k = &clients[i];
        if (!k->over || k->over == 3)
            rdplib_connection_get_counters(k->c, &k->n);
        printf("client %u heard %u wrong %u sent %u refused %u over %d reason %u dup-number %u old-number %u dup-message %u repeated %u\n", k->index, k->next, k->wrong,
               k->sent, k->refused, k->over, k->reason, k->n.discarded_dup_seqnum, k->n.discarded_old_seqnum, k->n.duplicate_reliable_packets_rx,
               k->n.reliable_packets_retransmitted);
    }
    fflush(stdout);
    _Exit(0);
}
