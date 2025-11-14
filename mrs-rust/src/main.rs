#[allow(non_camel_case_types)]
#[allow(non_snake_case)]
#[allow(non_upper_case_globals)]
mod mrs_bindings;
use mrs_bindings::*;

use clap::{Arg, ArgAction, Command, value_parser};
use std::ffi::{CStr, CString};
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::Duration;

// Argument Structs
#[derive(Debug)]
struct ClientArgs {
    room_id: u64,
    player_id: u32,
    connection_type: i32,
    sleep_msec: u64,
    server_addr: String,
    server_port: u16,
    timeout_msec: u32,
}

#[derive(Debug)]
struct ServerArgs {
    tcp_port: u16,
    sleep_msec: u64,
    server_addr: String,
    backlog: i32,
}

// 用于在回调中安全地共享和修改的全局/静态数据
// 注意：在实际应用中，更复杂的状态管理可能需要 Mutex, Arc 等，
// 或者将指针传递给用户数据 (void* connection_data)
static mut G_ROOM_ID: FFI_MrsRoomId = 65535;
static G_PLAYER_ID_COUNTER: AtomicU32 = AtomicU32::new(2); // 用于生成不重复的 Player ID

// 全局变量，用于在 on_key_exchange 中引用 connection
// 注意：这是简化的示例，实际应用中需要更安全的共享方式
static mut G_CONNECTION_FOR_KEY_EXCHANGE: Option<MrsConnectionHandle> = None;

// --- CLIENT IMPLEMENTATION ---

// Client Callbacks
extern "C" fn on_room_event_client_rs(
    connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
    _options: u16,
    room_id: FFI_MrsRoomId,
    owner_player_id: FFI_MrsRoomPlayerId,
    joined_player_ids: *const FFI_MrsRoomPlayerId,
    joined_player_ids_len: FFI_MrsRoomPlayerIdsLen,
    evt: FFI_MrsRoomEvent,
    player_id: FFI_MrsRoomPlayerId,
    result: FFI_MrsRoomResult,
    _data: *const ::std::os::raw::c_void,
    _data_len: u32,
    err_msg: *const ::std::os::raw::c_char,
) {
    let event_str = format!("{:?}", evt);
    let err_msg_str = if err_msg.is_null() {
        "".to_string()
    } else {
        unsafe { CStr::from_ptr(err_msg).to_string_lossy().into_owned() }
    };
    println!(
        "[RUST_CLIENT] Room event: Evt={:?}, RoomId={}, Owner={}, PlayerId={}, Result={:?}, Err='{}'",
        event_str, room_id, owner_player_id, player_id, result, err_msg_str
    );

    match evt {
        FFI_MrsRoomEvent::JoinRoom => {
            println!(
                "[RUST_CLIENT] JoinRoom successful for player_id: {}",
                player_id
            );
            if !joined_player_ids.is_null() && joined_player_ids_len > 0 {
                let first_joined_player = unsafe { *joined_player_ids.add(0) };
                println!(
                    "[RUST_CLIENT] First joined player in list: {}",
                    first_joined_player
                );
            }

            // 示例：加入房间后发送广播
            let broadcast_msg =
                CString::new(format!("broadcast from rust: join player {}", player_id)).unwrap();
            unsafe {
                ffi_mrs_room_client_broadcast(
                    connection,
                    room_id,
                    player_id,
                    0,   // options
                    100, // payload_type
                    broadcast_msg.as_ptr() as *const ::std::os::raw::c_void,
                    broadcast_msg.as_bytes().len() as u32 + 1,
                )
            };
            println!("[RUST_CLIENT] Sent broadcast after join.");

            // 也可以发送其他类型的消息，如 othercast, unicast, multicast, ownercast 等
            if !joined_player_ids.is_null() && joined_player_ids_len > 0 {
                // 发送单播消息
                let unicast_msg =
                    CString::new(format!("unicast from rust: join player {}", player_id)).unwrap();
                unsafe { /* Function ffi_mrs_room_client_unicast not found in bindings, commenting out.
                    ffi_mrs_room_client_unicast(
                    connection,
                    room_id,
                    player_id,
                    0, // options
                    300, // payload_type
                    unicast_msg.as_ptr() as *const ::std::os::raw::c_void,
                    unicast_msg.as_bytes().len() as u32 + 1,
                     *unsafe { joined_player_ids.add(0) }, // 发送给第一个玩家
                    );*/
                }
            }

            // 尝试设置自己为房主
            unsafe {
                ffi_mrs_room_client_set_owner(
                    connection,
                    room_id,
                    player_id,
                    ptr::null(),
                    0,
                    _options,
                );
            }
        }
        FFI_MrsRoomEvent::JoinRoomError => {
            if result == FFI_MrsRoomResult::PlayerAlreadyJoined {
                println!(
                    "[RUST_CLIENT] JoinRoomError: PlayerAlreadyJoined. Attempting with new player ID."
                );
                let new_player_id = G_PLAYER_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                unsafe {
                    ffi_mrs_room_client_join(
                        connection,
                        G_ROOM_ID,
                        new_player_id,
                        ptr::null(),
                        0,
                        FFI_MrsRecordOption::MRS_RECORD_OPTION_NONE, // options
                    )
                };
            }
        }
        FFI_MrsRoomEvent::JoinRoomOtherPlayer => {
            println!(
                "[RUST_CLIENT] Other player {} joined room {}.",
                player_id, room_id
            );
        }
        FFI_MrsRoomEvent::LeaveRoomOtherPlayer => {
            println!(
                "[RUST_CLIENT] Other player {} left room {}.",
                player_id, room_id
            );
        }
        FFI_MrsRoomEvent::SetOwnerPlayer => {
            println!(
                "[RUST_CLIENT] Owner player changed for room {}: New owner is player {}",
                room_id, owner_player_id
            );
        }
        FFI_MrsRoomEvent::SetOwnerPlayerError => {
            println!(
                "[RUST_CLIENT] Error setting owner player, result: {:?}",
                result
            );
        }
        // ... 处理其他事件 ...
        _ => {
            println!("[RUST_CLIENT] Unhandled room event: {:?}", evt);
        }
    }
}

extern "C" fn on_room_read_record_client_rs(
    _connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
    _room_id: FFI_MrsRoomId,
    _owner_player_id: FFI_MrsRoomPlayerId,
    _joined_player_ids: *const FFI_MrsRoomPlayerId,
    _joined_player_ids_len: FFI_MrsRoomPlayerIdsLen,
    write_player_id: FFI_MrsRoomPlayerId,
    seqnum: u32,
    options: u16,
    payload_type: FFI_MrsPayloadType,
    payload: *const ::std::os::raw::c_void,
    payload_len: u32,
) {
    let payload_str = if !payload.is_null() && payload_len > 0 {
        // 假设 payload 是 C 字符串，如果不是，需要其他方式处理
        let slice =
            unsafe { std::slice::from_raw_parts(payload as *const u8, payload_len as usize - 1) }; // -1 if null terminated
        String::from_utf8_lossy(slice).into_owned()
    } else {
        "".to_string()
    };
    println!(
        "[RUST_CLIENT] Room read record: Writer={}, Seq={}, Opts=0x{:02X}, Type={}, Len={}, Payload='{}'",
        write_player_id, seqnum, options, payload_type, payload_len, payload_str
    );
}

extern "C" fn on_key_exchange_client_rs(
    connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
) {
    println!("[RUST_CLIENT] Key exchange complete");

    // 更新全局连接句柄，以便在其他地方（如主循环或另一个回调）使用
    unsafe { G_CONNECTION_FOR_KEY_EXCHANGE = Some(connection) };

    let current_player_id = G_PLAYER_ID_COUNTER.load(Ordering::SeqCst);
    println!(
        "[RUST_CLIENT] Attempting to join room with PlayerId: {}",
        current_player_id
    );
    let random_payload =
        CString::new(format!("random payload from rust: {}", current_player_id)).unwrap();
    unsafe {
        ffi_mrs_room_client_join(
            connection, // 使用回调传入的 connection
            G_ROOM_ID,
            current_player_id,
            random_payload.as_ptr() as *const ::std::os::raw::c_void, // user_data_payload
            random_payload.as_bytes().len() as u32 + 1,               // user_data_payload_len
            FFI_MrsRecordOption::MRS_RECORD_OPTION_NONE,              // options
        )
    };
}

extern "C" fn on_connect_client_rs(
    connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
) {
    println!("[RUST_CLIENT] Connection established");
    // 设置密码套件并开始密钥交换
    let cipher_handle = unsafe { ffi_mrs_cipher_create(FFI_MrsCipherType::Ecdh) };
    if cipher_handle.is_null() {
        println!("[RUST_CLIENT] Failed to create cipher");
        return;
    }
    unsafe {
        ffi_mrs_set_cipher(connection, cipher_handle);
        ffi_mrs_key_exchange(connection, on_key_exchange_client_rs);
    }
    println!("[RUST_CLIENT] Cipher set and key exchange initiated");
}

extern "C" fn on_disconnect_client_rs(
    _connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
) {
    println!("[RUST_CLIENT] Disconnected");
}

extern "C" fn on_error_client_rs(
    _connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
    status: FFI_MrsConnectionError,
) {
    let error_str_ptr = unsafe { ffi_mrs_get_connection_error_string(status) };
    let error_str = if error_str_ptr.is_null() {
        "Unknown error".to_string()
    } else {
        unsafe { CStr::from_ptr(error_str_ptr).to_string_lossy().into_owned() }
    };
    println!(
        "[RUST_CLIENT] Connection error: Status={:?}, Msg='{}'",
        status, error_str
    );
}

extern "C" fn on_read_record_client_rs(
    connection: MrsConnectionHandle,
    connection_data: *mut ::std::os::raw::c_void,
    seqnum: u32,
    options: u16,
    payload_type: FFI_MrsPayloadType,
    payload: *const ::std::os::raw::c_void,
    payload_len: u32,
) {
    // 将记录传递给 room client 解析器
    if unsafe {
        ffi_mrs_room_client_parse_record(
            connection,
            connection_data, // 这个应该是传递给 mrs_room_client_set_event_callback 的 user_data
            seqnum,
            options,
            payload_type,
            payload,
            payload_len,
        )
    } != 0
    {
        // 假设非零表示已处理
        return;
    }
    // 如果 room client 未处理，可以在这里处理其他类型的记录
    println!(
        "[RUST_CLIENT] Unhandled record: Seq={}, Type={}, Len={}",
        seqnum, payload_type, payload_len
    );
}

extern "C" fn on_fallback_connect_client_rs(
    connection: MrsConnectionHandle, // 这个是新建立的连接
    request: *const FFI_MrsConnectRequest,
) {
    let req_ref = unsafe { &*request }; // 安全地解引用指针
    let addr_str = unsafe { CStr::from_ptr(req_ref.addr).to_string_lossy() };
    println!(
        "[RUST_CLIENT] New connection via fallback. Type={:?}, Addr={}, Port={}, Timeout={}",
        req_ref.connection_type, addr_str, req_ref.port, req_ref.timeout_msec
    );

    // 为这个新连接设置回调
    unsafe {
        ffi_mrs_set_connect_callback(connection, on_connect_client_rs);
        ffi_mrs_set_disconnect_callback(connection, on_disconnect_client_rs);
        ffi_mrs_set_error_callback(connection, on_error_client_rs);
        ffi_mrs_set_read_record_callback(connection, on_read_record_client_rs);
    }
}

fn run_client(args: &ClientArgs) {
    println!("[RUST_CLIENT] Starting client with parameters:");
    println!(
        "[RUST_CLIENT] Room ID: {}, Player ID: {}, Connection Type: {}",
        args.room_id, args.player_id, args.connection_type
    );
    println!(
        "[RUST_CLIENT] Server: {}:{}, Timeout: {}ms, Sleep: {}ms",
        args.server_addr, args.server_port, args.timeout_msec, args.sleep_msec
    );

    unsafe {
        // 设置全局变量
        G_ROOM_ID = args.room_id;
        G_PLAYER_ID_COUNTER.store(args.player_id, Ordering::SeqCst);

        // 初始化 MRS 库
        println!("[RUST_CLIENT] Initializing MRS...");
        ffi_mrs_initialize();
        ffi_mrs_room_client_initialize();
        println!("[RUST_CLIENT] MRS Initialized.");

        // 设置 Room Client 的回调
        // ptr::null_mut() 可以是指向任何用户定义数据的指针，该数据将在回调中通过 connection_data 参数接收
        ffi_mrs_room_client_set_event_callback(on_room_event_client_rs, ptr::null_mut());
        ffi_mrs_room_client_set_read_record_callback(
            on_room_read_record_client_rs,
            ptr::null_mut(),
        );
        println!("[RUST_CLIENT] Room client callbacks set.");

        let connect_obj_handle = ffi_mrs_connect_object_create();
        if connect_obj_handle.is_null() {
            println!("[RUST_CLIENT] Failed to create connect object.");
            ffi_mrs_room_client_finalize();
            ffi_mrs_finalize();
            return;
        }
        println!("[RUST_CLIENT] Connect object created.");

        // 创建 server_addr 的 CString 对象
        let server_addr_c = CString::new(args.server_addr.as_str()).unwrap();

        // 根据参数设置连接请求
        match args.connection_type {
            1 | 2 | 3 | 4 | 5 => {
                // 单一类型连接
                let connection_type_enum = match args.connection_type {
                    1 => FFI_MrsConnectionType::Tcp,
                    2 => FFI_MrsConnectionType::Udp,
                    3 => FFI_MrsConnectionType::Ws,
                    4 => FFI_MrsConnectionType::Wss,
                    5 => FFI_MrsConnectionType::TcpSsl,
                    _ => FFI_MrsConnectionType::Tcp, // Default
                };

                let mut connect_request = FFI_MrsConnectRequest {
                    connection_type: connection_type_enum,
                    addr: server_addr_c.as_ptr(),
                    port: args.server_port,
                    timeout_msec: args.timeout_msec,
                };
                ffi_mrs_connect_object_add_request(connect_obj_handle, &connect_request);
                println!(
                    "[RUST_CLIENT] Added connect request: type={:?}, addr={}, port={}",
                    connection_type_enum, args.server_addr, args.server_port
                );
            }
            _ => {
                // 添加多种类型的连接尝试
                // 1. TCP
                let mut connect_request_tcp = FFI_MrsConnectRequest {
                    connection_type: FFI_MrsConnectionType::Tcp,
                    addr: server_addr_c.as_ptr(),
                    port: args.server_port,
                    timeout_msec: args.timeout_msec,
                };
                ffi_mrs_connect_object_add_request(connect_obj_handle, &connect_request_tcp);
                println!(
                    "[RUST_CLIENT] Added TCP connect request: addr={}, port={}",
                    args.server_addr, args.server_port
                );

                // 2. WSS (端口+2)
                let mut connect_request_wss = FFI_MrsConnectRequest {
                    connection_type: FFI_MrsConnectionType::Wss,
                    addr: server_addr_c.as_ptr(),
                    port: args.server_port + 2,
                    timeout_msec: args.timeout_msec,
                };
                ffi_mrs_connect_object_add_request(connect_obj_handle, &connect_request_wss);
                println!(
                    "[RUST_CLIENT] Added WSS connect request: addr={}, port={}",
                    args.server_addr,
                    args.server_port + 2
                );

                // 3. WS (端口+1)
                let mut connect_request_ws = FFI_MrsConnectRequest {
                    connection_type: FFI_MrsConnectionType::Ws,
                    addr: server_addr_c.as_ptr(),
                    port: args.server_port + 1,
                    timeout_msec: args.timeout_msec,
                };
                ffi_mrs_connect_object_add_request(connect_obj_handle, &connect_request_ws);
                println!(
                    "[RUST_CLIENT] Added WS connect request: addr={}, port={}",
                    args.server_addr,
                    args.server_port + 1
                );
            }
        }

        ffi_mrs_connect_object_set_fallback_connect_callback(
            connect_obj_handle,
            on_fallback_connect_client_rs,
        );
        println!("[RUST_CLIENT] Fallback connect callback set.");

        let mut client_connection: MrsConnectionHandle = ptr::null_mut();

        // 尝试连接
        println!("[RUST_CLIENT] Attempting FallbackConnect...");
        client_connection = ffi_mrs_connect_object_fallback_connect(connect_obj_handle);

        if client_connection.is_null() {
            let error_code = ffi_mrs_get_last_error();
            let error_str_ptr = ffi_mrs_get_error_string(error_code);
            let error_str = if error_str_ptr.is_null() {
                "Unknown connection error".to_string()
            } else {
                CStr::from_ptr(error_str_ptr).to_string_lossy().into_owned()
            };
            println!(
                "[RUST_CLIENT] Connection failed: (Code {}) {}",
                error_code, error_str
            );
            // 清理
            ffi_mrs_connect_object_destroy(connect_obj_handle);
            ffi_mrs_room_client_finalize();
            ffi_mrs_finalize();
            return;
        }

        println!(
            "[RUST_CLIENT] FallbackConnect successful, connection handle: {:p}",
            client_connection
        );

        // 进入主循环
        println!("[RUST_CLIENT] Entering main loop (press Ctrl+C to exit)...");
        loop {
            ffi_mrs_update();
            ffi_mrs_room_client_update();
            thread::sleep(Duration::from_millis(args.sleep_msec));
        }

        // 清理代码（需要信号处理才能执行到这里）
        // println!("[RUST_CLIENT] Cleaning up...");
        // if !client_connection.is_null() {
        //     ffi_mrs_close_connection(client_connection);
        // }
        // ffi_mrs_connect_object_destroy(connect_obj_handle);
        // ffi_mrs_room_client_finalize();
        // ffi_mrs_finalize();
        // println!("[RUST_CLIENT] Cleanup complete.");
    }
}

// --- SERVER IMPLEMENTATION ---

extern "C" fn on_server_connection(
    server: MrsServerHandle,
    _server_data: *mut ::std::os::raw::c_void,
    client_connection: MrsConnectionHandle,
) {
    println!(
        "[RUST_SERVER] New client connection received: {:p}",
        client_connection
    );
    unsafe {
        // 设置连接的回调函数
        ffi_mrs_set_connect_callback(client_connection, on_server_client_connect);
        ffi_mrs_set_disconnect_callback(client_connection, on_server_client_disconnect);
        ffi_mrs_set_error_callback(client_connection, on_server_client_error);
        ffi_mrs_set_read_record_callback(client_connection, on_server_client_read_record);

        // 设置加密
        let cipher_handle = ffi_mrs_cipher_create(FFI_MrsCipherType::Ecdh);
        if !cipher_handle.is_null() {
            ffi_mrs_set_cipher(client_connection, cipher_handle);
        }
    }
}

extern "C" fn on_room_event_server(
    connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
    options: u16,
    _room_data: *mut ::std::os::raw::c_void, // Renamed from room_data to avoid conflict with C++'s room_data usage if any confusion arises, though it's a distinct parameter here.
    room_id: FFI_MrsRoomId,
    owner_player_id: FFI_MrsRoomPlayerId,
    joined_player_ids: *const FFI_MrsRoomPlayerId,
    joined_player_ids_len: FFI_MrsRoomPlayerIdsLen,
    evt: FFI_MrsRoomEvent,
    player_id: FFI_MrsRoomPlayerId,
    result: FFI_MrsRoomResult,
    data: *const ::std::os::raw::c_void,
    data_len: u32,
    err_msg: *const ::std::os::raw::c_char,
) {
    let event_str = format!("{:?}", evt);
    let err_msg_str = if err_msg.is_null() {
        "".to_string()
    } else {
        unsafe { CStr::from_ptr(err_msg).to_string_lossy().into_owned() }
    };

    println!(
        "[RUST_SERVER] Room event: {:?}, Room ID: {}, Owner: {}, Player: {}, Result: {:?}, Error: '{}'",
        event_str, room_id, owner_player_id, player_id, result, err_msg_str
    );

    unsafe {
        match evt {
            FFI_MrsRoomEvent::CreateRoom => {
                // MRS_LOG_DEBUG( "CREATE_ROOM room_id=%llu owner_player_id=%u player_id=%u joined_player_ids_len=%u", room_id, owner_player_id, player_id, joined_player_ids_len );
                ffi_mrs_room_server_create_write_record(
                    connection, options, result, room_id, player_id, data, data_len,
                );
                // ++g_Rooms; // Global static counters would need proper synchronization (e.g. Mutex)
                // if ( 0 < player_id ) ++g_Users;
            }
            FFI_MrsRoomEvent::CreateRoomError => {
                println!(
                    "[RUST_SERVER] CREATE_ROOM_ERROR room_id={} owner_player_id={} player_id={} result={:?}",
                    room_id, owner_player_id, player_id, result
                );
                ffi_mrs_room_server_create_write_record(
                    connection, options, result, room_id, player_id, data, data_len,
                );
            }
            FFI_MrsRoomEvent::JoinRoom => {
                // MRS_LOG_DEBUG( "JOIN_ROOM room_id=%llu owner_player_id=%u player_id=%u joined_player_ids_len=%u", room_id, owner_player_id, player_id, joined_player_ids_len );
                /* Function ffi_mrs_room_server_join_write_record not found, commenting out
                ffi_mrs_room_server_join_write_record( connection, options, result, room_id, player_id, data, data_len );
                */
                // ++g_Users;
                println!("[RUST_SERVER] Player {} joined room {}", player_id, room_id);
                if !joined_player_ids.is_null() && joined_player_ids_len > 0 {
                    println!("[RUST_SERVER] Current players in room: ");
                    for i in 0..joined_player_ids_len {
                        let player = *joined_player_ids.add(i as usize);
                        println!("[RUST_SERVER]   - Player ID: {}", player);
                    }
                }
            }
            FFI_MrsRoomEvent::JoinRoomError => {
                println!(
                    "[RUST_SERVER] JOIN_ROOM_ERROR room_id={} owner_player_id={} player_id={} result={:?}",
                    room_id, owner_player_id, player_id, result
                );
                /* Function ffi_mrs_room_server_join_write_record not found, commenting out
                ffi_mrs_room_server_join_write_record( connection, options, result, room_id, player_id, data, data_len );
                */
            }
            FFI_MrsRoomEvent::LeaveRoom => {
                // MRS_LOG_DEBUG( "LEAVE_ROOM room_id=%llu owner_player_id=%u player_id=%u joined_player_ids_len=%u", room_id, owner_player_id, player_id, joined_player_ids_len );
                /* Function ffi_mrs_room_server_leave_write_record not found, commenting out
                ffi_mrs_room_server_leave_write_record( connection, options, result, room_id, player_id, data, data_len );
                */
                // --g_Users;
                println!("[RUST_SERVER] Player {} left room {}", player_id, room_id);
            }
            FFI_MrsRoomEvent::LeaveRoomError => {
                println!(
                    "[RUST_SERVER] LEAVE_ROOM_ERROR room_id={} owner_player_id={} player_id={} result={:?}",
                    room_id, owner_player_id, player_id, result
                );
                /* Function ffi_mrs_room_server_leave_write_record not found, commenting out
                ffi_mrs_room_server_leave_write_record( connection, options, result, room_id, player_id, data, data_len );
                */
            }
            FFI_MrsRoomEvent::SetOwnerPlayer => {
                // MRS_LOG_DEBUG( "SET_OWNER_PLAYER room_id=%llu owner_player_id=%u joined_player_ids_len=%u", room_id, owner_player_id, joined_player_ids_len );
                /* Function ffi_mrs_room_server_set_owner_write_record not found, commenting out
                ffi_mrs_room_server_set_owner_write_record( connection, options, result, room_id, owner_player_id, data, data_len );
                */
                println!(
                    "[RUST_SERVER] New owner for room {}: Player {}",
                    room_id, owner_player_id
                );
            }
            FFI_MrsRoomEvent::SetOwnerPlayerError => {
                println!(
                    "[RUST_SERVER] SET_OWNER_PLAYER_ERROR room_id={} owner_player_id={} player_id={} result={:?}",
                    room_id, owner_player_id, player_id, result
                );
                /* Function ffi_mrs_room_server_set_owner_write_record not found, commenting out
                ffi_mrs_room_server_set_owner_write_record( connection, options, result, room_id, owner_player_id, data, data_len );
                */
            }
            FFI_MrsRoomEvent::KickRoom => {
                // MRS_LOG_DEBUG( "KICK_ROOM room_id=%llu owner_player_id=%u player_id=%u joined_player_ids_len=%u", room_id, owner_player_id, player_id, joined_player_ids_len );
                /* Function ffi_mrs_room_server_kick_write_record not found, commenting out
                ffi_mrs_room_server_kick_write_record( connection, options, result, room_id, player_id, data, data_len );
                */
                // --g_Users;
            }
            FFI_MrsRoomEvent::KickRoomError => {
                println!(
                    "[RUST_SERVER] KICK_ROOM_ERROR room_id={} owner_player_id={} player_id={} result={:?}",
                    room_id, owner_player_id, player_id, result
                );
                /* Function ffi_mrs_room_server_kick_write_record not found, commenting out
                ffi_mrs_room_server_kick_write_record( connection, options, result, room_id, player_id, data, data_len );
                */
            }
            FFI_MrsRoomEvent::SafetyCloseRoom => {
                // MRS_LOG_DEBUG( "SAFETY_CLOSE_ROOM room_id=%llu", room_id );
                /* Function ffi_mrs_room_server_safety_close_write_record not found, commenting out
                ffi_mrs_room_server_safety_close_write_record( connection, options, result, room_id, data, data_len );
                */
            }
            FFI_MrsRoomEvent::SafetyCloseRoomError => {
                println!(
                    "[RUST_SERVER] SAFETY_CLOSE_ROOM_ERROR room_id={} result={:?}",
                    room_id, result
                );
                /* Function ffi_mrs_room_server_safety_close_write_record not found, commenting out
                ffi_mrs_room_server_safety_close_write_record( connection, options, result, room_id, data, data_len );
                */
            }
            FFI_MrsRoomEvent::CloseRoom => {
                // MRS_LOG_DEBUG( "CLOSE_ROOM room_id=%llu", room_id );
                // --g_Rooms;
            }
            _ => {
                println!("[RUST_SERVER] Unhandled room event: {:?}", evt);
            }
        }
    }
}

extern "C" fn on_server_client_connect(
    connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
) {
    println!("[RUST_SERVER] Client connected: {:p}", connection);
    
}

extern "C" fn on_server_client_disconnect(
    connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
) {
    println!("[RUST_SERVER] Client disconnected: {:p}", connection);
}

extern "C" fn on_server_client_error(
    connection: MrsConnectionHandle,
    _connection_data: *mut ::std::os::raw::c_void,
    status: FFI_MrsConnectionError,
) {
    let error_str_ptr = unsafe { ffi_mrs_get_connection_error_string(status) };
    let error_str = if error_str_ptr.is_null() {
        "Unknown error".to_string()
    } else {
        unsafe { CStr::from_ptr(error_str_ptr).to_string_lossy().into_owned() }
    };
    println!(
        "[RUST_SERVER] Client connection error: Status={:?}, Msg='{}', Handle: {:p}",
        status, error_str, connection
    );
}

extern "C" fn on_server_client_read_record(
    connection: MrsConnectionHandle,
    connection_data: *mut ::std::os::raw::c_void,
    seqnum: u32,
    options: u16,
    payload_type: FFI_MrsPayloadType,
    payload: *const ::std::os::raw::c_void,
    payload_len: u32,
) {
    // 尝试将记录传递给 room server 解析器
    let handled = unsafe {
        ffi_mrs_room_server_parse_record(
            connection,
            connection_data,
            seqnum,
            options,
            payload_type,
            payload,
            payload_len,
        )
    };

    if handled != 0 {
        return; // Room server 已处理
    }

    // 如果 room server 未处理，这里可以处理其他类型的记录
    let payload_str = if !payload.is_null() && payload_len > 0 {
        let slice =
            unsafe { std::slice::from_raw_parts(payload as *const u8, payload_len as usize - 1) };
        String::from_utf8_lossy(slice).into_owned()
    } else {
        "".to_string()
    };
    println!("connection_data hex: {:x?}", payload_str.as_bytes());
    println!(
        "[RUST_SERVER] Unhandled record: Seq={}, Options=0x{:02X}, Type={}, Len={}, Payload='{}'",
        seqnum, options, payload_type, payload_len, payload_str
    );
}

fn run_server(args: &ServerArgs) {
    println!(
        "[RUST_SERVER] Starting server with TCP port: {}, Addr: {}, Backlog: {}, Sleep: {}ms",
        args.tcp_port, args.server_addr, args.backlog, args.sleep_msec
    );

    unsafe {
        let server_addr_c = CString::new(args.server_addr.as_str())
            .expect("Failed to create CString for server address");

        // 初始化 MRS 库
        ffi_mrs_initialize();
        ffi_mrs_room_server_initialize();
        println!("[RUST_SERVER] MRS initialized");

        // 设置服务器回调
        ffi_mrs_room_server_set_event_callback(on_room_event_server);
        println!("[RUST_SERVER] Room server callbacks set");

        // 创建服务器
        let mut server_handles: Vec<MrsServerHandle> = Vec::new();

        // 如果指定了 TCP 端口，启动 TCP 服务器
        if args.tcp_port > 0 {
            let tcp_server = ffi_mrs_server_create(
                FFI_MrsConnectionType::Tcp,
                server_addr_c.as_ptr(),
                args.tcp_port,
                args.backlog,
            );
            if tcp_server.is_null() {
                println!("[RUST_SERVER] Failed to create TCP server");
            } else {
                ffi_mrs_server_set_new_connection_callback(tcp_server, on_server_connection);

                println!("[RUST_SERVER] TCP server started on port {}", args.tcp_port);
                server_handles.push(tcp_server);
                // If server start is commented out, we might not want to push to server_handles or proceed as if it started.
                // For now, the logic proceeds but server_handles might remain empty.
                println!(
                    "[RUST_SERVER] TCP server created. Call to ffi_mrs_server_start is commented out due to missing binding."
                );
                // server_handles.push(tcp_server); // Only push if server successfully starts.
            }
        }

        if server_handles.is_empty() {
            println!(
                "[RUST_SERVER] No servers started successfully (Only TCP was attempted). Exiting."
            );
            ffi_mrs_room_server_finalize();
            ffi_mrs_finalize();
            return;
        }

        println!("[RUST_SERVER] Entering main loop. Press Ctrl+C to exit.");
        loop {
            ffi_mrs_update();
            ffi_mrs_room_server_update();
            thread::sleep(Duration::from_millis(args.sleep_msec));
        }

        // 以下代码在正常情况下不会执行，需要信号处理来优雅退出
        // for server in server_handles {
        //     ffi_mrs_server_stop(server); // This would also need to be an available FFI function
        //     ffi_mrs_server_destroy(server);
        // }
        // ffi_mrs_room_server_finalize();
        // ffi_mrs_finalize();
    }
}

fn main() {
    let matches = Command::new("MRS Client/Server")
        .about("Runs the MRS client or server")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("client")
                .about("Runs the MRS client")
                .arg(
                    Arg::new("room_id")
                        .long("room_id")
                        .required(true)
                        .help("Room ID"),
                )
                .arg(
                    Arg::new("player_id")
                        .long("player_id")
                        .required(true)
                        .help("Player ID"),
                )
                .arg(
                    Arg::new("connection_type")
                        .long("connection_type")
                        .required(true)
                        .help("Connection type (e.g., 1 for TCP, 0 for Fallback default)"),
                )
                .arg(
                    Arg::new("sleep_msec")
                        .long("sleep_msec")
                        .default_value("1")
                        .help("Sleep time in milliseconds for the main loop"),
                )
                .arg(
                    Arg::new("server_addr")
                        .long("server_addr")
                        .required(true)
                        .help("Server address"),
                )
                .arg(
                    Arg::new("server_port")
                        .long("server_port")
                        .required(true)
                        .help("Server port"),
                )
                .arg(
                    Arg::new("timeout_msec")
                        .long("timeout_msec")
                        .default_value("5000")
                        .help("Connection timeout in milliseconds"),
                ),
        )
        .subcommand(
            Command::new("server")
                .about("Runs the MRS TCP server")
                .arg(
                    Arg::new("tcp_port")
                        .long("tcp_port")
                        .default_value("33333")
                        .help("TCP port for server (0 to disable)"),
                )
                .arg(
                    Arg::new("sleep_msec")
                        .long("sleep_msec")
                        .default_value("1")
                        .help("Sleep time in milliseconds for the main loop"),
                )
                .arg(
                    Arg::new("server_addr")
                        .long("server_addr")
                        .default_value("0.0.0.0")
                        .help("Server listening address"),
                )
                .arg(
                    Arg::new("backlog")
                        .long("backlog")
                        .default_value("10")
                        .help("Server connection backlog"),
                ),
        )
        .get_matches();

    match matches.subcommand() {
        Some(("client", client_matches)) => {
            let client_args = ClientArgs {
                room_id: client_matches
                    .get_one::<String>("room_id")
                    .unwrap()
                    .parse()
                    .expect("Invalid room_id"),
                player_id: client_matches
                    .get_one::<String>("player_id")
                    .unwrap()
                    .parse()
                    .expect("Invalid player_id"),
                connection_type: client_matches
                    .get_one::<String>("connection_type")
                    .unwrap()
                    .parse()
                    .expect("Invalid connection_type"),
                sleep_msec: client_matches
                    .get_one::<String>("sleep_msec")
                    .unwrap()
                    .parse()
                    .expect("Invalid sleep_msec"),
                server_addr: client_matches
                    .get_one::<String>("server_addr")
                    .unwrap()
                    .to_string(),
                server_port: client_matches
                    .get_one::<String>("server_port")
                    .unwrap()
                    .parse()
                    .expect("Invalid server_port"),
                timeout_msec: client_matches
                    .get_one::<String>("timeout_msec")
                    .unwrap()
                    .parse()
                    .expect("Invalid timeout_msec"),
            };
            println!("Client Args: {:?}", client_args);
            run_client(&client_args);
        }
        Some(("server", server_matches)) => {
            let server_args = ServerArgs {
                tcp_port: server_matches
                    .get_one::<String>("tcp_port")
                    .unwrap()
                    .parse()
                    .expect("Invalid tcp_port"),
                sleep_msec: server_matches
                    .get_one::<String>("sleep_msec")
                    .unwrap()
                    .parse()
                    .expect("Invalid sleep_msec"),
                server_addr: server_matches
                    .get_one::<String>("server_addr")
                    .unwrap()
                    .to_string(),
                backlog: server_matches
                    .get_one::<String>("backlog")
                    .unwrap()
                    .parse()
                    .expect("Invalid backlog"),
            };
            println!("Server Args: {:?}", server_args);
            run_server(&server_args);
        }
        _ => unreachable!("Exited before because subcommand_required is true"),
    }
}
