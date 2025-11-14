#include "mrs_ffi.h"

// 包含 MRS C++ 库的必要头文件
// 这些路径和文件名是假设的，请根据实际情况调整
#include <mrs.hpp>      // 可能包含 mrs_initialize, mrs_finalize, mrs_update, mrs_sleep
#include <mrs/connect.hpp>
#include <mrs_room/client.hpp>     // 包含 mrs::Connect, MrsConnection 等
#include <mrs_room/server.hpp>
// --- Helper for connection_data in callbacks ---
// C++ callbacks often use std::function or lambdas to capture context.
// For C FFI, we rely on the void* user_data parameter.
// The C++ mrs library seems to take C-style function pointers and a void* data argument,
// which simplifies things. If it expected std::function, we'd need wrappers.

// --- Global mrs::Connect object simulation for client ---
// The example room_client.cpp uses a global `static mrs::Connect g_Connect;`
// To make this manageable via FFI without true globals in the FFI layer itself (which is tricky),
// we can wrap an mrs::Connect instance in an opaque handle.

extern "C" {

// --- Core MRS Functions ---
void ffi_mrs_initialize() {
    mrs_initialize(); // Assuming mrs_initialize might take an optional config struct
}

void ffi_mrs_finalize() {
    mrs_finalize();
}

void ffi_mrs_update() {
    mrs_update();
}

void ffi_mrs_sleep(uint32_t msec) {
    mrs_sleep(msec);
}

const char* ffi_mrs_get_error_string(int error_code) {
    // This depends on how mrs_get_error_string is actually defined.
    // If mrs_get_last_error() returns a specific error type/enum that
    // mrs_get_error_string accepts, that's better.
    // The example uses mrs_get_error_string(mrs_get_last_error()).
    // For now, assuming it takes the direct code.
    return mrs_get_error_string(static_cast<MrsError>(error_code));
}

int ffi_mrs_get_last_error() {
    return static_cast<int>(mrs_get_last_error());
}

const char* ffi_mrs_get_connection_error_string(FFI_MrsConnectionError status) {
    return mrs_get_connection_error_string(static_cast<MrsConnectionError>(status));
}

// --- Connection Management (Client-side using ConnectObject) ---
MrsConnectObjectHandle ffi_mrs_connect_object_create() {
    // mrs::Connect in C++ is likely not heap-allocated in the example.
    // If we need to manage its lifecycle for FFI, we should new/delete it.
    return reinterpret_cast<MrsConnectObjectHandle>(new mrs::Connect());
}

void ffi_mrs_connect_object_destroy(MrsConnectObjectHandle conn_obj_handle) {
    delete reinterpret_cast<mrs::Connect*>(conn_obj_handle);
}

void ffi_mrs_connect_object_add_request(MrsConnectObjectHandle conn_obj_handle, const FFI_MrsConnectRequest* request) {
    if (!conn_obj_handle || !request) return;
    mrs::Connect* conn_obj = reinterpret_cast<mrs::Connect*>(conn_obj_handle);
    
    mrs::Connect::Request cpp_request;
    cpp_request.connection_type = static_cast<MrsConnectionType>(request->connection_type);
    cpp_request.addr = request->addr;
    cpp_request.port = request->port;
    cpp_request.timeout_msec = request->timeout_msec;
    
    conn_obj->AddRequest(&cpp_request);
}

// We need a way to pass user_data for the FFI_FnOnFallbackConnect if the C++ API doesn't directly support it with SetFallbackConnectCallback.
// Often, such user_data is stored alongside the callback pointer or captured if using C++ wrappers.
// The `room_client.cpp` doesn't show user_data with `SetFallbackConnectCallback`.
// If mrs::Connect can store a `void* userdata` to be passed to the callback, that's ideal.
// Otherwise, a global map or wrapper struct might be needed, which is more complex.
// For now, assuming the C++ mrs::Connect::SetFallbackConnectCallback has a void* param or the callback itself is sufficient.
// The provided C++ signature for on_fallback_connect is: void on_fallback_connect( MrsConnection connection, const mrs::Connect::Request* request )
// It does not take a user_data. This means user_data for this specific callback must be managed externally or associated with the MrsConnectObjectHandle.

// Simpler approach: the C++ callback directly calls the FFI C callback.
// This requires the C++ mrs::Connect to accept a C-style callback.
// The example `g_Connect.SetFallbackConnectCallback(on_fallback_connect);` suggests it does.
// The FFI callback signature provided to C++ must match what C++ expects.
// Let's assume we need to wrap the FFI_FnOnFallbackConnect to adapt its signature if it differs from what mrs::Connect::SetFallbackConnectCallback expects.
// Or, more simply, the user data for this specific callback might be associated with the connect object itself.

// For now, directly pass the C callback if the signatures are compatible.
// The `on_fallback_connect` in `room_client.cpp` takes `(MrsConnection, const mrs::Connect::Request*)`.
// Our FFI `FFI_FnOnFallbackConnect` takes `(MrsConnectionHandle, const FFI_MrsConnectRequest*)`. Types are compatible.

// A static wrapper function or a member function (if mrs::Connect could be extended or has a user_data field)
// would be needed to call the FFI_FnOnFallbackConnect with its associated user_data.
// Since mrs::Connect is from an external library, we can't easily modify it.
// A common pattern is to have a static map from MrsConnectObjectHandle to {FFI_FnOnFallbackConnect, void* user_data}.
// For simplicity, I'll assume the callback itself is enough for now or user_data is not needed for this specific callback.
// The `on_fallback_connect` in the sample doesn't use `connection_data`.
static FFI_FnOnFallbackConnect g_fallback_cb = nullptr; // Simplified: assumes one global callback for now for any connect object.
                                                      // A map from handle to callback is better for multiple objects.
static void internal_on_fallback_connect_adapter(MrsConnection connection, const mrs::Connect::Request* request_cpp) {
    if (g_fallback_cb) {
        FFI_MrsConnectRequest ffi_request;
        ffi_request.connection_type = static_cast<FFI_MrsConnectionType>(request_cpp->connection_type);
        ffi_request.addr = request_cpp->addr;
        ffi_request.port = request_cpp->port;
        ffi_request.timeout_msec = request_cpp->timeout_msec;
        g_fallback_cb(reinterpret_cast<MrsConnectionHandle>(connection), &ffi_request);
    }
}


void ffi_mrs_connect_object_set_fallback_connect_callback(MrsConnectObjectHandle conn_obj_handle, FFI_FnOnFallbackConnect cb) {
    if (!conn_obj_handle) return;
    mrs::Connect* conn_obj = reinterpret_cast<mrs::Connect*>(conn_obj_handle);
    g_fallback_cb = cb; // Store the FFI callback
    conn_obj->SetFallbackConnectCallback(cb ? internal_on_fallback_connect_adapter : nullptr);
}


MrsConnectionHandle ffi_mrs_connect_object_fallback_connect(MrsConnectObjectHandle conn_obj_handle) {
    if (!conn_obj_handle) return nullptr;
    mrs::Connect* conn_obj = reinterpret_cast<mrs::Connect*>(conn_obj_handle);
    return reinterpret_cast<MrsConnectionHandle>(conn_obj->FallbackConnect());
}

// --- Direct Connection Callbacks ---
// The mrs_set_*_callback functions in C++ likely take (MrsConnection, CCallbackType, void* userData)
void ffi_mrs_set_connect_callback(MrsConnectionHandle connection, FFI_FnOnConnect cb) {
    mrs_set_connect_callback(reinterpret_cast<MrsConnection>(connection), reinterpret_cast<MrsConnectCallback>(cb));
}
void ffi_mrs_set_disconnect_callback(MrsConnectionHandle connection, FFI_FnOnDisconnect cb) {
    mrs_set_disconnect_callback(reinterpret_cast<MrsConnection>(connection), reinterpret_cast<MrsDisconnectCallback>(cb));
}
void ffi_mrs_set_error_callback(MrsConnectionHandle connection, FFI_FnOnError cb) {
    mrs_set_error_callback(reinterpret_cast<MrsConnection>(connection), reinterpret_cast<MrsErrorCallback>(cb));
}
void ffi_mrs_set_read_record_callback(MrsConnectionHandle connection, FFI_FnOnReadRecord cb) {
    mrs_set_read_record_callback(reinterpret_cast<MrsConnection>(connection), reinterpret_cast<MrsReadRecordCallback>(cb));
}

void ffi_mrs_close_connection(MrsConnectionHandle connection) {
    mrs_close(reinterpret_cast<MrsConnection>(connection));
}

// --- Cipher/Key Exchange ---
MrsCipherHandle ffi_mrs_cipher_create(FFI_MrsCipherType cipher_type) {
    return reinterpret_cast<MrsCipherHandle>(mrs_cipher_create(static_cast<MrsCipherType>(cipher_type)));
}
void ffi_mrs_set_cipher(MrsConnectionHandle connection, MrsCipherHandle cipher_handle) {
    mrs_set_cipher(reinterpret_cast<MrsConnection>(connection), reinterpret_cast<MrsCipher>(cipher_handle));
}
void ffi_mrs_key_exchange(MrsConnectionHandle connection, FFI_FnOnKeyExchange cb) { 
    mrs_key_exchange(reinterpret_cast<MrsConnection>(connection), reinterpret_cast<MrsKeyExchangeCallback>(cb));
}

void ffi_mrs_set_ssl_certificate_data(const char* cert_data) {
    mrs_set_ssl_certificate_data(cert_data);
}
void ffi_mrs_set_ssl_private_key_data(const char* key_data) {
    mrs_set_ssl_private_key_data(key_data);
}

int ffi_mrs_write_record(MrsConnectionHandle connection, uint16_t options, FFI_MrsPayloadType payload_type, const void* payload, uint32_t payload_len) {
    return mrs_write_record(reinterpret_cast<MrsConnection>(connection), options, payload_type, payload, payload_len);
}


// --- MRS Room Client Functions ---
void ffi_mrs_room_client_initialize() {
    mrs_room_client_initialize();
}
void ffi_mrs_room_client_finalize() {
    mrs_room_client_finalize();
}
void ffi_mrs_room_client_update() {
    mrs_room_client_update();
}

void ffi_mrs_room_client_set_event_callback(FFI_FnOnRoomEventClient cb) {
    mrs_room_client_set_event_callback(reinterpret_cast<MrsRoomClientEventCallback>(cb));
}
void ffi_mrs_room_client_set_read_record_callback(FFI_FnOnRoomReadRecordClient cb) {
    mrs_room_client_set_read_record_callback(reinterpret_cast<MrsRoomClientReadRecordCallback>(cb));
}

int ffi_mrs_room_client_parse_record(MrsConnectionHandle connection, void* connection_data, uint32_t seqnum, uint16_t options, FFI_MrsPayloadType payload_type, const void* payload, uint32_t payload_len) {
    return mrs_room_client_parse_record(reinterpret_cast<MrsConnection>(connection), connection_data, seqnum, options, payload_type, payload, payload_len);
}

void ffi_mrs_room_client_join(MrsConnectionHandle connection, FFI_MrsRoomId room_id, FFI_MrsRoomPlayerId player_id, const void* user_data_payload, uint32_t user_data_payload_len, FFI_MrsRecordOption options) {
    mrs_room_client_join(reinterpret_cast<MrsConnection>(connection), room_id, player_id, user_data_payload, user_data_payload_len, options);
}

void ffi_mrs_room_client_broadcast(MrsConnectionHandle connection, FFI_MrsRoomId room_id, FFI_MrsRoomPlayerId sender_player_id, uint16_t options, FFI_MrsPayloadType payload_type, const void* payload, uint32_t payload_len) {
    mrs_room_client_broadcast(reinterpret_cast<MrsConnection>(connection), room_id, sender_player_id, options, payload_type, payload, payload_len);
}
// ... Implementations for othercast, unicast, multicast, ownercast ...

void ffi_mrs_room_client_set_owner(MrsConnectionHandle connection, FFI_MrsRoomId room_id, FFI_MrsRoomPlayerId new_owner_player_id, const void* user_data_payload, uint32_t user_data_payload_len, uint16_t options) {
    mrs_room_client_set_owner(reinterpret_cast<MrsConnection>(connection), room_id, new_owner_player_id, user_data_payload, user_data_payload_len, options);
}

int64_t ffi_mrs_room_client_get_safety_unix_time(MrsConnectionHandle connection, FFI_MrsRoomId room_id) {
    return mrs_room_client_get_safety_unix_time(reinterpret_cast<MrsConnection>(connection), room_id);
}


// --- MRS Room Server Functions ---
void ffi_mrs_room_server_initialize() {
    mrs_room_server_initialize();
}
void ffi_mrs_room_server_finalize() {
    mrs_room_server_finalize();
}
void ffi_mrs_room_server_update() {
    mrs_room_server_update();
}

MrsServerHandle ffi_mrs_server_create(FFI_MrsConnectionType type, const char* addr, uint16_t port, int32_t backlog) {
    return reinterpret_cast<MrsServerHandle>(mrs_server_create(static_cast<MrsConnectionType>(type), addr, port, backlog));
}
void ffi_mrs_close_server(MrsServerHandle server_handle) {
    mrs_close(reinterpret_cast<MrsServer>(server_handle));
}

void ffi_mrs_server_set_new_connection_callback(MrsServerHandle server, FFI_FnOnNewConnection cb) {
    mrs_server_set_new_connection_callback(reinterpret_cast<MrsServer>(server), reinterpret_cast<MrsNewConnectionCallback>(cb));
}

void ffi_mrs_room_server_set_event_callback(FFI_FnOnRoomEventServer cb) {
    mrs_room_server_set_event_callback(reinterpret_cast<MrsRoomServerEventCallback>(cb));
}

int ffi_mrs_room_server_parse_record(MrsConnectionHandle client_connection, void* client_connection_data, uint32_t seqnum, uint16_t options, FFI_MrsPayloadType payload_type, const void* payload, uint32_t payload_len) {
    return mrs_room_server_parse_record(reinterpret_cast<MrsConnection>(client_connection), client_connection_data, seqnum, options, payload_type, payload, payload_len);
}

void ffi_mrs_room_server_create_write_record(MrsConnectionHandle client_connection, uint16_t options, FFI_MrsRoomResult result, FFI_MrsRoomId room_id, FFI_MrsRoomPlayerId player_id, const void* data, uint32_t data_len) {
    mrs_room_server_create_write_record(reinterpret_cast<MrsConnection>(client_connection), options, static_cast<MrsRoomResult>(result), room_id, player_id, data, data_len);
}
// ... Implementations for join_write_record, leave_write_record, etc. ...

void ffi_mrs_room_server_leave(MrsConnectionHandle client_connection, void* client_connection_data, uint16_t options, const void* data, uint32_t data_len) {
    mrs_room_server_leave(reinterpret_cast<MrsConnection>(client_connection), client_connection_data, options, data, data_len);
}

} // extern "C"