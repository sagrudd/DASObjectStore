providers="garage rustfs"
workloads="large-object small-object concurrent-client crash-restart-ingest interrupted-write metadata-recovery disk-full simulated-disk-removal ssd-ingest-hdd-destage"

is_supported_provider() {
  case "$1" in
    garage|rustfs) return 0 ;;
    *) return 1 ;;
  esac
}

is_supported_workload() {
  case "$1" in
    large-object|small-object|concurrent-client|crash-restart-ingest|interrupted-write|metadata-recovery|disk-full|simulated-disk-removal|ssd-ingest-hdd-destage) return 0 ;;
    *) return 1 ;;
  esac
}

expected_report_path() {
  output_root="$1"
  provider="$2"
  workload="$3"

  case "$workload" in
    concurrent-client)
      echo "$output_root/$provider/workloads/$workload/summary.tsv"
      ;;
    *)
      echo "$output_root/$provider/workloads/$workload/report.tsv"
      ;;
  esac
}

report_input_size() {
  [ -f "$1" ] && [ -r "$1" ] && [ -s "$1" ] || return 1
  report_bytes="$(wc -c < "$1")" || return 1
  report_bytes="$(printf '%s' "$report_bytes" | tr -d ' ')" || return 1
  case "$report_bytes" in
    ''|*[!0-9]*) return 1 ;;
  esac
  case "$report_bytes" in
    *[1-9]*) printf '%s\n' "$report_bytes" ;;
    *) return 1 ;;
  esac
}
