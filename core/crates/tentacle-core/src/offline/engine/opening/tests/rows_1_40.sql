INSERT INTO session_cache VALUES ('compte-1', '{"Name":"Knaoxtest"}', '{"downloads":true}', 1700000000000, 1900000000000);
INSERT INTO settings VALUES ('wifi_only', '0'), ('background_transfers', '1'), ('hevc_tag_repair', '1'),
  ('prepare_tag', 'mabcdefghijklmnopqrstuvw'), ('resume-token:media/enroute/original-ms3.mkv.part', 'Zm9v'),
  ('rights_hidden', '{"compte-2":["film"]}');
INSERT INTO files (item_id, media_source_id, variant, preset, rel_path, expected_size, bytes_done, status, created_at,
  updated_at, subtitles_json, subtitles_done)
  VALUES ('film', 'ms1', 'original', NULL, 'media/film/original-ms1.mkv', 11, 11, 'complete', 1, 2,
  '[{"index":3,"format":"srt","langTag":"fre"}]', 1);
INSERT INTO files (item_id, media_source_id, variant, preset, rel_path, expected_size, bytes_done, status, created_at,
  updated_at, audio_stream_index, phase, retry_count, last_error_at)
  VALUES ('episode', 'ms2', 'light', 'p720', 'media/episode/light-ms2-p720.mp4', 9, 7, 'complete', 3, 4, 2, NULL, 1, 5);
INSERT INTO files (item_id, media_source_id, variant, rel_path, expected_size, bytes_done, status, created_at, updated_at,
  paused_by_user, next_retry_at)
  VALUES ('enroute', 'ms3', 'original', 'media/enroute/original-ms3.mkv', 100, 5, 'paused', 5, 6, 1, 1800000000001);
INSERT INTO files (item_id, media_source_id, variant, rel_path, expected_size, bytes_done, status, created_at, updated_at,
  source_path)
  VALUES ('titre-jf', 'ms4', 'original', 'media/titre-jf/original-ms4.flac', 7, 7, 'complete', 7, 8,
  '/api/downloads/original/titre-jf');
INSERT INTO claims (jellyfin_user_id, file_id, auto_delete_after_watch, created_at, auto_delete_delay_minutes,
  delete_scheduled_at)
  VALUES ('compte-1', 1, 0, 1, 0, NULL), ('compte-2', 1, 1, 2, 60, 1800003600), ('compte-1', 2, 1, 3, 1440, NULL),
  ('compte-1', 3, 0, 5, 0, NULL), ('compte-1', 4, 0, 7, 0, NULL);
INSERT INTO item_meta (item_id, kind, library_id, runtime_ticks, images_state, created_at, updated_at, title, meta_version,
  library_name, library_type)
  VALUES ('film', 'movie', 'lib-1', 72000000000, 'item,primary', 1, 2, 'Le Film', 6, 'Films', 'movies'),
  ('enroute', 'movie', NULL, NULL, NULL, 5, 6, 'En route', 0, NULL, NULL);
INSERT INTO item_meta (item_id, kind, series_id, season_id, runtime_ticks, created_at, updated_at, title, series_name,
  index_number, parent_index_number, meta_version)
  VALUES ('episode', 'episode', 'serie', 'saison', 18000000000, 3, 4, 'L''episode', 'La Serie', 3, 2, 6);
INSERT INTO playback_state VALUES ('compte-1', 'film', 36000000000, 0, 1700000000000),
  ('compte-2', 'film', 0, 1, 1700000000001), ('compte-1', 'episode', 0, 1, 1700000000002);
INSERT INTO report_queue (jellyfin_user_id, item_id, position_ticks, played, occurred_at_utc, synced)
  VALUES ('compte-1', 'film', 36000000000, 0, 1700000000000, 0), ('compte-1', 'episode', 0, 1, 1700000000002, 1);
INSERT INTO music_meta VALUES ('titre-jf', 'jf:titre-jf', 'library', 'Le Titre', 'L''Artiste', 'L''Album', 'jf:album', 1, 4,
  201000, '/api/x.jpg', 'media/titre-jf/cover.jpg', '{"key":"jf:titre-jf"}', 7, 8);
INSERT INTO music_collections VALUES ('compte-1', 'playlist:jf:p1', 'playlist', 'Ma playlist', NULL, NULL,
  '["jf:titre-jf"]', 7, 8);
