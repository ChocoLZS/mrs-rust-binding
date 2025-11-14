#ifndef MRS_FFI_H
#define MRS_FFI_H

#include <stdint.h>
#include <stddef.h> // For size_t, though uint32_t is often used for lengths

#ifdef __cplusplus
extern "C" {
#endif

// --- Opaque Handles ---
// 代表 C++ MRS 库中的各种对象句柄
typedef struct MrsConnectionOpaque* MrsConnectionHandle;
typedef struct MrsServerOpaque* MrsServerHandle;
typedef struct MrsCipherOpaque* MrsCipherHandle;
// 用于模拟 mrs::Connect g_Connect 的行为
typedef struct MrsConnectObjectOpaque* MrsConnectObjectHandle;


// --- Basic Types ---
typedef uint64_t FFI_MrsRoomId;
typedef uint32_t FFI_MrsRoomPlayerId;
typedef uint32_t FFI_MrsRoomPlayerIdsLen; // 或者 size_t
typedef uint16_t FFI_MrsRecordOption;
typedef uint16_t FFI_MrsPayloadType; // 示例中 payload_type 是 uint16

// --- Enums (基于示例代码推断，具体值需参考MRS头文件) ---

typedef enum {
    FFI_MRS_CONNECTION_TYPE_NONE = 0,
    FFI_MRS_CONNECTION_TYPE_TCP = 1,
    FFI_MRS_CONNECTION_TYPE_UDP = 2,
    FFI_MRS_CONNECTION_TYPE_WS = 3,
    FFI_MRS_CONNECTION_TYPE_WSS = 4,
    FFI_MRS_CONNECTION_TYPE_TCP_SSL = 5,
    // ... 其他可能的值
} FFI_MrsConnectionType;

typedef enum {
    FFI_MRS_CIPHER_TYPE_ECDH = 0, // MRS_CIPHER_TYPE_ECDH
    // ... 其他类型
} FFI_MrsCipherType;

typedef enum {
    FFI_MRS_ROOM_EVENT_JOIN_ROOM,
    FFI_MRS_ROOM_EVENT_JOIN_ROOM_ERROR,
    FFI_MRS_ROOM_EVENT_JOIN_ROOM_OTHER_PLAYER,
    FFI_MRS_ROOM_EVENT_LEAVE_ROOM,
    FFI_MRS_ROOM_EVENT_LEAVE_ROOM_ERROR,
    FFI_MRS_ROOM_EVENT_LEAVE_ROOM_OTHER_PLAYER,
    FFI_MRS_ROOM_EVENT_SET_OWNER_PLAYER,
    FFI_MRS_ROOM_EVENT_SET_OWNER_PLAYER_ERROR,
    FFI_MRS_ROOM_EVENT_KICK_ROOM,
    FFI_MRS_ROOM_EVENT_KICK_ROOM_ERROR,
    FFI_MRS_ROOM_EVENT_KICK_ROOM_OTHER_PLAYER,
    FFI_MRS_ROOM_EVENT_BROADCAST_ERROR,
    FFI_MRS_ROOM_EVENT_OTHERCAST_ERROR,
    FFI_MRS_ROOM_EVENT_UNICAST_ERROR,
    FFI_MRS_ROOM_EVENT_MULTICAST_ERROR,
    FFI_MRS_ROOM_EVENT_OWNERCAST_ERROR,
    // Server events
    FFI_MRS_ROOM_EVENT_CREATE_ROOM,
    FFI_MRS_ROOM_EVENT_CREATE_ROOM_ERROR,
    FFI_MRS_ROOM_EVENT_SAFETY_CLOSE_ROOM,
    FFI_MRS_ROOM_EVENT_SAFETY_CLOSE_ROOM_ERROR,
    FFI_MRS_ROOM_EVENT_CLOSE_ROOM,
    FFI_MRS_ROOM_EVENT_UNKNOWN // 兜底
} FFI_MrsRoomEvent;

typedef enum {
    FFI_MRS_ROOM_RESULT_SUCCESS = 0, // 假设
    FFI_MRS_ROOM_RESULT_PLAYER_ALREADY_JOINED,
    // ... 其他结果码
    FFI_MRS_ROOM_RESULT_UNKNOWN_ERROR
} FFI_MrsRoomResult;

typedef enum {
    FFI_MRS_CONNECT_ERROR,
    FFI_MRS_CONNECT_TIMEOUT,
    // ... 其他错误码
    FFI_MRS_CONNECTION_ERROR_UNKNOWN
} FFI_MrsConnectionError;

// --- Constants ---
// 例如: MRS_RECORD_OPTION_ON_CRYPT, 具体值需从MRS头文件确认
#define FFI_MRS_RECORD_OPTION_ON_CRYPT (1 << 0) // 示例值

// --- Structs ---
typedef struct {
    FFI_MrsConnectionType connection_type;
    const char* addr;
    uint16_t port;
    uint32_t timeout_msec;
} FFI_MrsConnectRequest;


// --- Callback Function Pointer Types ---

// Client Callbacks
typedef void (*FFI_FnOnRoomEventClient)(
    MrsConnectionHandle connection,
    void* connection_data, // 用户自定义数据指针
    uint16_t options,
    FFI_MrsRoomId room_id,
    FFI_MrsRoomPlayerId owner_player_id,
    const FFI_MrsRoomPlayerId* joined_player_ids,
    FFI_MrsRoomPlayerIdsLen joined_player_ids_len,
    FFI_MrsRoomEvent evt,
    FFI_MrsRoomPlayerId player_id,
    FFI_MrsRoomResult result,
    const void* data,
    uint32_t data_len,
    const char* err_msg
);

typedef void (*FFI_FnOnRoomReadRecordClient)(
    MrsConnectionHandle connection,
    void* connection_data,
    FFI_MrsRoomId room_id,
    FFI_MrsRoomPlayerId owner_player_id,
    const FFI_MrsRoomPlayerId* joined_player_ids,
    FFI_MrsRoomPlayerIdsLen joined_player_ids_len,
    FFI_MrsRoomPlayerId write_player_id,
    uint32_t seqnum,
    uint16_t options,
    FFI_MrsPayloadType payload_type,
    const void* payload,
    uint32_t payload_len
);

typedef void (*FFI_FnOnKeyExchange)(MrsConnectionHandle connection, void* connection_data);
typedef void (*FFI_FnOnConnect)(MrsConnectionHandle connection, void* connection_data);
typedef void (*FFI_FnOnDisconnect)(MrsConnectionHandle connection, void* connection_data);
typedef void (*FFI_FnOnError)(MrsConnectionHandle connection, void* connection_data, FFI_MrsConnectionError status);
typedef void (*FFI_FnOnReadRecord)(MrsConnectionHandle connection, void* connection_data, uint32_t seqnum, uint16_t options, FFI_MrsPayloadType payload_type, const void* payload, uint32_t payload_len);
typedef void (*FFI_FnOnFallbackConnect)(MrsConnectionHandle connection, const FFI_MrsConnectRequest* request); // connection_data 通常由 MrsConnectObjectHandle 管理

// Server Callbacks
typedef void (*FFI_FnOnRoomEventServer)(
    MrsConnectionHandle connection, // 注意：服务器端事件回调中，这个可能是指特定客户端的连接
    void* connection_data, // 客户端连接的用户数据
    uint16_t options,
    void* room_data,       // 房间的用户数据
    FFI_MrsRoomId room_id,
    FFI_MrsRoomPlayerId owner_player_id,
    const FFI_MrsRoomPlayerId* joined_player_ids,
    FFI_MrsRoomPlayerIdsLen joined_player_ids_len,
    FFI_MrsRoomEvent evt,
    FFI_MrsRoomPlayerId player_id,
    FFI_MrsRoomResult result,
    const void* data,
    uint32_t data_len,
    const char* err_msg
);

typedef void (*FFI_FnOnNewConnection)(MrsServerHandle server, void* server_data, MrsConnectionHandle client_connection);
// Server 的 on_disconnect, on_error, on_read_record 与 client 类似，但 context 不同
// FFI_FnOnDisconnectServer, FFI_FnOnErrorServer, FFI_FnOnReadRecordServer ...


// --- Core MRS Functions ---
void ffi_mrs_initialize();
void ffi_mrs_finalize();
void ffi_mrs_update();
void ffi_mrs_sleep(uint32_t msec);

const char* ffi_mrs_get_error_string(int error_code); // 假设 mrs_get_last_error() 返回 int
int ffi_mrs_get_last_error();
const char* ffi_mrs_get_connection_error_string(FFI_MrsConnectionError status);

// Connection Management (Client-side using ConnectObject)
MrsConnectObjectHandle ffi_mrs_connect_object_create();
void ffi_mrs_connect_object_destroy(MrsConnectObjectHandle conn_obj_handle);
void ffi_mrs_connect_object_add_request(MrsConnectObjectHandle conn_obj_handle, const FFI_MrsConnectRequest* request);
void ffi_mrs_connect_object_set_fallback_connect_callback(MrsConnectObjectHandle conn_obj_handle, FFI_FnOnFallbackConnect cb);
// void* user_data for on_fallback_connect can be associated with conn_obj_handle if needed
MrsConnectionHandle ffi_mrs_connect_object_fallback_connect(MrsConnectObjectHandle conn_obj_handle);


// Direct Connection Callbacks (once connection is established)
void ffi_mrs_set_connect_callback(MrsConnectionHandle connection, FFI_FnOnConnect cb);
void ffi_mrs_set_disconnect_callback(MrsConnectionHandle connection, FFI_FnOnDisconnect cb);
void ffi_mrs_set_error_callback(MrsConnectionHandle connection, FFI_FnOnError cb);
void ffi_mrs_set_read_record_callback(MrsConnectionHandle connection, FFI_FnOnReadRecord cb);

void ffi_mrs_close_connection(MrsConnectionHandle connection); // Renamed from mrs_close to avoid conflict with server close

// Cipher/Key Exchange
MrsCipherHandle ffi_mrs_cipher_create(FFI_MrsCipherType cipher_type);
void ffi_mrs_set_cipher(MrsConnectionHandle connection, MrsCipherHandle cipher_handle);
void ffi_mrs_key_exchange(MrsConnectionHandle connection, FFI_FnOnKeyExchange cb);

// SSL (Server-side, but might be used by client for client certs too)
void ffi_mrs_set_ssl_certificate_data(const char* cert_data);
void ffi_mrs_set_ssl_private_key_data(const char* key_data);

// Generic Record Writing (primarily server, but client might have simple writes too)
int ffi_mrs_write_record(MrsConnectionHandle connection, uint16_t options, FFI_MrsPayloadType payload_type, const void* payload, uint32_t payload_len);


// --- MRS Room Client Functions ---
void ffi_mrs_room_client_initialize();
void ffi_mrs_room_client_finalize();
void ffi_mrs_room_client_update();

void ffi_mrs_room_client_set_event_callback(FFI_FnOnRoomEventClient cb);
void ffi_mrs_room_client_set_read_record_callback(FFI_FnOnRoomReadRecordClient cb);

int ffi_mrs_room_client_parse_record(
    MrsConnectionHandle connection, void* connection_data, // Passed to callbacks
    uint32_t seqnum, uint16_t options, FFI_MrsPayloadType payload_type,
    const void* payload, uint32_t payload_len
);

void ffi_mrs_room_client_join(
    MrsConnectionHandle connection, FFI_MrsRoomId room_id, FFI_MrsRoomPlayerId player_id,
    const void* user_data_payload, uint32_t user_data_payload_len, FFI_MrsRecordOption options
);
// void ffi_mrs_room_client_leave(...); // Similar to join

void ffi_mrs_room_client_broadcast(
    MrsConnectionHandle connection, FFI_MrsRoomId room_id, FFI_MrsRoomPlayerId sender_player_id,
    uint16_t options, FFI_MrsPayloadType payload_type,
    const void* payload, uint32_t payload_len
);
// ... othercast, unicast, multicast, ownercast ...

void ffi_mrs_room_client_set_owner(
    MrsConnectionHandle connection, FFI_MrsRoomId room_id, FFI_MrsRoomPlayerId new_owner_player_id,
    const void* user_data_payload, uint32_t user_data_payload_len, uint16_t options // options from room_event callback
);

int64_t ffi_mrs_room_client_get_safety_unix_time(MrsConnectionHandle connection, FFI_MrsRoomId room_id); // Return type assumed int64_t for unix time


// --- MRS Room Server Functions ---
void ffi_mrs_room_server_initialize();
void ffi_mrs_room_server_finalize();
void ffi_mrs_room_server_update();

MrsServerHandle ffi_mrs_server_create(FFI_MrsConnectionType type, const char* addr, uint16_t port, int32_t backlog);
void ffi_mrs_close_server(MrsServerHandle server_handle); // Renamed from mrs_close

void ffi_mrs_server_set_new_connection_callback(MrsServerHandle server, FFI_FnOnNewConnection cb);
// Server can also have mrs_set_error_callback per server instance
// void ffi_mrs_server_set_error_callback(MrsServerHandle server, FFI_FnOnError cb, void* user_data);


void ffi_mrs_room_server_set_event_callback(FFI_FnOnRoomEventServer cb);

int ffi_mrs_room_server_parse_record(
    MrsConnectionHandle client_connection, void* client_connection_data,
    uint32_t seqnum, uint16_t options, FFI_MrsPayloadType payload_type,
    const void* payload, uint32_t payload_len
);

// Functions for server to send/broadcast events (these are called by the server's room event callback in the example)
void ffi_mrs_room_server_create_write_record(MrsConnectionHandle client_connection, uint16_t options, FFI_MrsRoomResult result, FFI_MrsRoomId room_id, FFI_MrsRoomPlayerId player_id, const void* data, uint32_t data_len);
// ... join_write_record, leave_write_record, set_owner_write_record, kick_write_record, safety_close_write_record ...

void ffi_mrs_room_server_leave(MrsConnectionHandle client_connection, void* client_connection_data, uint16_t options, const void* data, uint32_t data_len);


#ifdef __cplusplus
} // extern "C"
#endif

#endif // MRS_FFI_H