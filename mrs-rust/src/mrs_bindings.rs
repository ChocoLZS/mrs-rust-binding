use std::os::raw::{c_char, c_void, c_int, c_ushort, c_uint, c_ulonglong, c_short, c_longlong};

// --- Opaque Handles ---
#[repr(C)] pub struct MrsConnectionOpaque { _private: [u8; 0] }
pub type MrsConnectionHandle = *mut MrsConnectionOpaque;

#[repr(C)] pub struct MrsServerOpaque { _private: [u8; 0] }
pub type MrsServerHandle = *mut MrsServerOpaque;

#[repr(C)] pub struct MrsCipherOpaque { _private: [u8; 0] }
pub type MrsCipherHandle = *mut MrsCipherOpaque;

#[repr(C)] pub struct MrsConnectObjectOpaque { _private: [u8; 0] }
pub type MrsConnectObjectHandle = *mut MrsConnectObjectOpaque;

// --- Basic Types ---
pub type FFI_MrsRoomId = c_ulonglong;
pub type FFI_MrsRoomPlayerId = c_uint;
pub type FFI_MrsRoomPlayerIdsLen = c_uint;
pub type FFI_MrsPayloadType = c_ushort;

// --- Enums (Mirroring C FFI enums) ---
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FFI_MrsConnectionType {
    None = 0,
    Tcp = 1,
    Udp = 2,
    Ws = 3,
    Wss = 4,
    TcpSsl = 5,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FFI_MrsCipherType {
    None = 0,
    Ecdh = 1,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FFI_MrsRoomEvent {
    JoinRoom,
    JoinRoomError,
    JoinRoomOtherPlayer,
    LeaveRoom,
    LeaveRoomError,
    LeaveRoomOtherPlayer,
    SetOwnerPlayer,
    SetOwnerPlayerError,
    KickRoom,
    KickRoomError,
    KickRoomOtherPlayer,
    BroadcastError,
    OthercastError,
    UnicastError,
    MulticastError,
    OwnercastError,
    CreateRoom,
    CreateRoomError,
    SafetyCloseRoom,
    SafetyCloseRoomError,
    CloseRoom,
    Unknown,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FFI_MrsRoomResult {
    Success = 0,
    PlayerAlreadyJoined,
    UnknownError,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FFI_MrsConnectionError {
    ConnectError,
    ConnectTimeout,
    Unknown,
}

// --- Constants ---
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FFI_MrsRecordOption {
    MRS_RECORD_OPTION_NONE = 0x00,
    MRS_RECORD_OPTION_ON_CRYPT = 0x01,
    MRS_RECORD_OPTION_ON_UDP_UNRELIABLE = 0x02,
    MRS_RECORD_OPTION_ON_UDP_UNSEQUENCED = 0x04,
}

// --- Structs ---
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FFI_MrsConnectRequest {
    pub connection_type: FFI_MrsConnectionType,
    pub addr: *const c_char,
    pub port: c_ushort,
    pub timeout_msec: c_uint,
}

// --- Callback Function Pointer Types ---
pub type FFI_FnOnRoomEventClient = extern "C" fn(
    connection: MrsConnectionHandle,
    connection_data: *mut c_void,
    options: c_ushort,
    room_id: FFI_MrsRoomId,
    owner_player_id: FFI_MrsRoomPlayerId,
    joined_player_ids: *const FFI_MrsRoomPlayerId,
    joined_player_ids_len: FFI_MrsRoomPlayerIdsLen,
    evt: FFI_MrsRoomEvent,
    player_id: FFI_MrsRoomPlayerId,
    result: FFI_MrsRoomResult,
    data: *const c_void,
    data_len: c_uint,
    err_msg: *const c_char,
);

pub type FFI_FnOnRoomReadRecordClient = extern "C" fn(
    connection: MrsConnectionHandle,
    connection_data: *mut c_void,
    room_id: FFI_MrsRoomId,
    owner_player_id: FFI_MrsRoomPlayerId,
    joined_player_ids: *const FFI_MrsRoomPlayerId,
    joined_player_ids_len: FFI_MrsRoomPlayerIdsLen,
    write_player_id: FFI_MrsRoomPlayerId,
    seqnum: c_uint,
    options: c_ushort,
    payload_type: FFI_MrsPayloadType,
    payload: *const c_void,
    payload_len: c_uint,
);

pub type FFI_FnOnKeyExchange = extern "C" fn(connection: MrsConnectionHandle, connection_data: *mut c_void);
pub type FFI_FnOnConnect = extern "C" fn(connection: MrsConnectionHandle, connection_data: *mut c_void);
pub type FFI_FnOnDisconnect = extern "C" fn(connection: MrsConnectionHandle, connection_data: *mut c_void);
pub type FFI_FnOnError = extern "C" fn(connection: MrsConnectionHandle, connection_data: *mut c_void, status: FFI_MrsConnectionError);
pub type FFI_FnOnReadRecord = extern "C" fn(connection: MrsConnectionHandle, connection_data: *mut c_void, seqnum: c_uint, options: c_ushort, payload_type: FFI_MrsPayloadType, payload: *const c_void, payload_len: c_uint);
pub type FFI_FnOnFallbackConnect = extern "C" fn(connection: MrsConnectionHandle, request: *const FFI_MrsConnectRequest);


pub type FFI_FnOnRoomEventServer = extern "C" fn(
    connection: MrsConnectionHandle,
    connection_data: *mut c_void,
    options: c_ushort,
    room_data: *mut c_void,
    room_id: FFI_MrsRoomId,
    owner_player_id: FFI_MrsRoomPlayerId,
    joined_player_ids: *const FFI_MrsRoomPlayerId,
    joined_player_ids_len: FFI_MrsRoomPlayerIdsLen,
    evt: FFI_MrsRoomEvent,
    player_id: FFI_MrsRoomPlayerId,
    result: FFI_MrsRoomResult,
    data: *const c_void,
    data_len: c_uint,
    err_msg: *const c_char,
);

pub type FFI_FnOnNewConnection = extern "C" fn(server: MrsServerHandle, server_data: *mut c_void, client_connection: MrsConnectionHandle);


#[link(name = "mrs_ffi")] // 链接到编译后的 mrs_ffi 库
unsafe extern "C" {
    // --- Core MRS Functions ---
    pub fn ffi_mrs_initialize();
    pub fn ffi_mrs_finalize();
    pub fn ffi_mrs_update();
    pub fn ffi_mrs_sleep(msec: c_uint);
    pub fn ffi_mrs_get_error_string(error_code: c_int) -> *const c_char;
    pub fn ffi_mrs_get_last_error() -> c_int;
    pub fn ffi_mrs_get_connection_error_string(status: FFI_MrsConnectionError) -> *const c_char;

    // Connection Management (Client-side using ConnectObject)
    pub fn ffi_mrs_connect_object_create() -> MrsConnectObjectHandle;
    pub fn ffi_mrs_connect_object_destroy(conn_obj_handle: MrsConnectObjectHandle);
    pub fn ffi_mrs_connect_object_add_request(conn_obj_handle: MrsConnectObjectHandle, request: *const FFI_MrsConnectRequest);
    pub fn ffi_mrs_connect_object_set_fallback_connect_callback(conn_obj_handle: MrsConnectObjectHandle, cb: FFI_FnOnFallbackConnect);
    pub fn ffi_mrs_connect_object_fallback_connect(conn_obj_handle: MrsConnectObjectHandle) -> MrsConnectionHandle;
    
    // Direct Connection Callbacks
    pub fn ffi_mrs_set_connect_callback(connection: MrsConnectionHandle, cb: FFI_FnOnConnect);
    pub fn ffi_mrs_set_disconnect_callback(connection: MrsConnectionHandle, cb: FFI_FnOnDisconnect);
    pub fn ffi_mrs_set_error_callback(connection: MrsConnectionHandle, cb: FFI_FnOnError);
    pub fn ffi_mrs_set_read_record_callback(connection: MrsConnectionHandle, cb: FFI_FnOnReadRecord);
    pub fn ffi_mrs_close_connection(connection: MrsConnectionHandle);

    // Cipher/Key Exchange
    pub fn ffi_mrs_cipher_create(cipher_type: FFI_MrsCipherType) -> MrsCipherHandle;
    pub fn ffi_mrs_set_cipher(connection: MrsConnectionHandle, cipher_handle: MrsCipherHandle);
    pub fn ffi_mrs_key_exchange(connection: MrsConnectionHandle, cb: FFI_FnOnKeyExchange);
    
    pub fn ffi_mrs_set_ssl_certificate_data(cert_data: *const c_char);
    pub fn ffi_mrs_set_ssl_private_key_data(key_data: *const c_char);
    
    pub fn ffi_mrs_write_record(connection: MrsConnectionHandle, options: c_ushort, payload_type: FFI_MrsPayloadType, payload: *const c_void, payload_len: c_uint) -> c_int;

    // --- MRS Room Client Functions ---
    pub fn ffi_mrs_room_client_initialize();
    pub fn ffi_mrs_room_client_finalize();
    pub fn ffi_mrs_room_client_update();
    pub fn ffi_mrs_room_client_set_event_callback(cb: FFI_FnOnRoomEventClient, user_data: *mut c_void);
    pub fn ffi_mrs_room_client_set_read_record_callback(cb: FFI_FnOnRoomReadRecordClient, user_data: *mut c_void);
    pub fn ffi_mrs_room_client_parse_record(connection: MrsConnectionHandle, connection_data: *mut c_void, seqnum: c_uint, options: c_ushort, payload_type: FFI_MrsPayloadType, payload: *const c_void, payload_len: c_uint) -> c_int;
    pub fn ffi_mrs_room_client_join(connection: MrsConnectionHandle, room_id: FFI_MrsRoomId, player_id: FFI_MrsRoomPlayerId, user_data_payload: *const c_void, user_data_payload_len: c_uint, options: FFI_MrsRecordOption);
    pub fn ffi_mrs_room_client_broadcast(connection: MrsConnectionHandle, room_id: FFI_MrsRoomId, sender_player_id: FFI_MrsRoomPlayerId, options: c_ushort, payload_type: FFI_MrsPayloadType, payload: *const c_void, payload_len: c_uint);
    // ... othercast, unicast, multicast, ownercast ...
    pub fn ffi_mrs_room_client_set_owner(connection: MrsConnectionHandle, room_id: FFI_MrsRoomId, new_owner_player_id: FFI_MrsRoomPlayerId, user_data_payload: *const c_void, user_data_payload_len: c_uint, options: c_ushort);
    pub fn ffi_mrs_room_client_get_safety_unix_time(connection: MrsConnectionHandle, room_id: FFI_MrsRoomId) -> c_longlong;

    // --- MRS Room Server Functions ---
    pub fn ffi_mrs_room_server_initialize();
    pub fn ffi_mrs_room_server_finalize();
    pub fn ffi_mrs_room_server_update();
    pub fn ffi_mrs_server_create(r#type: FFI_MrsConnectionType, addr: *const c_char, port: c_ushort, backlog: i32) -> MrsServerHandle;
    pub fn ffi_mrs_close_server(server_handle: MrsServerHandle);
    pub fn ffi_mrs_server_set_new_connection_callback(server: MrsServerHandle, cb: FFI_FnOnNewConnection);
    pub fn ffi_mrs_room_server_set_event_callback(cb: FFI_FnOnRoomEventServer);
    pub fn ffi_mrs_room_server_parse_record(client_connection: MrsConnectionHandle, client_connection_data: *mut c_void, seqnum: c_uint, options: c_ushort, payload_type: FFI_MrsPayloadType, payload: *const c_void, payload_len: c_uint) -> c_int;
    pub fn ffi_mrs_room_server_create_write_record(client_connection: MrsConnectionHandle, options: c_ushort, result: FFI_MrsRoomResult, room_id: FFI_MrsRoomId, player_id: FFI_MrsRoomPlayerId, data: *const c_void, data_len: c_uint);
    // ... join_write_record, leave_write_record, etc. ...
    pub fn ffi_mrs_room_server_leave(client_connection: MrsConnectionHandle, client_connection_data: *mut c_void, options: c_ushort, data: *const c_void, data_len: c_uint);
}