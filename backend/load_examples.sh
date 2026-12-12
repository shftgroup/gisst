#!/usr/bin/env zsh

# Some PSX games that support memory cards you can get and put into examples/data/psx:
#  https://archive.org/details/magic-castle-2021-07-may
#  https://nitroyuash.itch.io/petscop-restored

BUILD_CLI=true
for arg in "$@"; do
  case "$arg" in
    --no-build)
      BUILD_CLI=false
      ;;
    -h|--help)
      echo "Usage: $0 [--no-build]"
      echo "  --no-build  Use \`gisst-cli\` and \`init-indices\` found in \$PATH instead of building"
      exit 0
      ;;
    *)
      echo "Unknown argument: $arg" >&2
      echo "Usage: $0 [--no-build]" >&2
      exit 1
      ;;
  esac
done

if $BUILD_CLI; then
    GISST_CLI=./target/debug/gisst-cli
    INIT_INDICES=./target/debug/init-indices
else
    GISST_CLI=gisst-cli
    INIT_INDICES=init-indices
fi

if "${STOP_ON_ERR:-false}"; then
  set -e
  set -o pipefail
fi

source .env

export GISST_CONFIG_PATH=./config
export MEILI_URL=$MEILI_URL
export MEILI_API_KEY=$MEILI_API_KEY
export MEILI_MASTER_KEY=$MEILI_MASTER_KEY
GISST_CI=${GISST_CI:-false}
if ! $GISST_CI; then
    PSX_ENV=./examples/records/psx/psx_pcsx_rearmed_environment.json
    GB_ENV=./examples/records/gb/gambatte_environment.json
    V86_FREEDOS_ENV=./examples/records/v86/freedos_environment.json
    V86_WIN31_ENV=./examples/records/v86/win_31_environment.json
else
    PSX_ENV=./examples/records/psx/psx_pcsx_rearmed_ci_environment.json
    GB_ENV=./examples/records/gb/gambatte_ci_environment.json
    V86_FREEDOS_ENV=./examples/records/v86/freedos_ci_environment.json
fi

# To ensure we don't get different results at different times, touch every file to ensure it has the same ATIME/MTIME
find examples/data/ -type f -exec touch -t 202401010101.01 '{}' ';'

# Build most recent GISST Command Line Interface if needed
if $BUILD_CLI; then
  cargo build --bin init-indices
  cargo build --bin gisst-cli
fi

# Initialize search index
"$INIT_INDICES" $MEILI_URL $MEILI_API_KEY

# Create default creator
uuid_0=00000000000000000000000000000000
"$GISST_CLI" creator create --json-string "{\"creator_id\":\"${uuid_0}\",\"creator_username\":\"GISST\",\"creator_full_name\":\"GISST Test Script\"}"
# Create default screenshot
"$GISST_CLI" screenshot create --force-uuid "$uuid_0" ./examples/data/default_screenshot.png

function update_version
{
    local hashfile=$1
    local env=$2
    local CORE_VERSION=$(cat $hashfile)
    cat $env | jq ".environment_core_version=\"$CORE_VERSION\"" > /tmp/env.json
    mv /tmp/env.json $env
}

# Create environments for examples
uuid_nes_fceumm=00000000000000000000000000000000
uuid_snes9x=00000000000000000000000000000001
uuid_v86_freedos=00000000000000000000000000000002
uuid_v86_win_31=00000000000000000000000000000003
uuid_n64=00000000000000000000000000000064
uuid_pcsx=00000000000000000000000000000065
uuid_gambatte=00000000000000000000000000000066
uuid_sameboy=00000000000000000000000000000067
uuid_vba_next=00000000000000000000000000000068
uuid_vice_x64=00000000000000000000000000000070
if ! $GISST_CI; then
    "$GISST_CLI" add-core ../build/cores/fceumm_libretro.json
    update_version ../build/cores/fceumm_libretro.hash examples/records/nes/nes_fceumm_environment.json
    "$GISST_CLI" add-core ../build/cores/sameboy_libretro.json
    update_version ../build/cores/sameboy_libretro.hash examples/records/gb/sameboy_environment.json
    "$GISST_CLI" add-core ../build/cores/snes9x_libretro.json
    update_version ../build/cores/snes9x_libretro.hash examples/records/snes/snes_snes9x_environment.json
    "$GISST_CLI" add-core ../build/cores/vba_next_libretro.json
    update_version ../build/cores/vba_next_libretro.hash examples/records/gba/vba_environment.json
    "$GISST_CLI" add-core ../build/cores/vice_x64_libretro.json
    update_version ../build/cores/vice_x64_libretro.hash examples/records/c64/vice_x64_environment.json
    "$GISST_CLI" add-core ../build/cores/mupen64plus_next_libretro.json
    update_version ../build/cores/mupen64plus_next_libretro.hash examples/records/n64/mupen64plus_next_environment.json
fi
"$GISST_CLI" add-core ../build/cores/gambatte_libretro.json
update_version ../build/cores/gambatte_libretro.hash $GB_ENV
"$GISST_CLI" add-core ../build/cores/pcsx_rearmed_libretro.json
update_version ../build/cores/pcsx_rearmed_libretro.hash $PSX_ENV
"$GISST_CLI" add-core ../build/v86.json
update_version ../build/v86.hash $V86_FREEDOS_ENV

for ncore in ../build/native_cores/*_libretro.*; do
  FNAME=$(basename "$ncore")
  COREMETA="${FNAME%%.*}.json"
  echo "add native core $FNAME for $COREMETA"
  "$GISST_CLI" add-native-core "../build/cores/${COREMETA}" "${ncore}" || echo "failed to load native core"
done

if ! $GISST_CI; then
update_version ../build/v86.hash $V86_WIN31_ENV
"$GISST_CLI" environment create --json-file ./examples/records/nes/nes_fceumm_environment.json
"$GISST_CLI" environment create --json-file ./examples/records/snes/snes_snes9x_environment.json
"$GISST_CLI" environment create --json-file ./examples/records/c64/vice_x64_environment.json
"$GISST_CLI" environment create --json-file ./examples/records/n64/mupen64plus_next_environment.json
"$GISST_CLI" environment create --json-file ./examples/records/gba/vba_environment.json
"$GISST_CLI" environment create --json-file ./examples/records/gb/sameboy_environment.json
"$GISST_CLI" environment create --json-file $V86_WIN31_ENV --environment-config-string '{"bios":{"url":"seabios.bin"},"vga_bios":{"url":"vgabios.bin"},"memory_size": 67108864, "hda":{"url":"$CONTENT0","async":true,"fixed_chunk_size":44194304}}'
fi
"$GISST_CLI" environment create --json-file $V86_FREEDOS_ENV --environment-config-string '{"bios":{"url":"seabios.bin"},"vga_bios":{"url":"vgabios.bin"},"fda":{"url":"$CONTENT0","async":true,"fixed_chunk_size":44194304}, "memory_size":16777216}'
"$GISST_CLI" environment create --json-file $PSX_ENV
"$GISST_CLI" environment create --json-file $GB_ENV


# Set up counter for work / instance UUID
uuid_counter=1000

get_uuid_from_counter() {
  if [ "$uuid_counter" -lt 10 ]
  then
    echo "0000000000000000000000000000000${uuid_counter}"
  elif [ "$uuid_counter" -lt 100 ]
  then
    echo "000000000000000000000000000000${uuid_counter}"
  elif [ "$uuid_counter" -lt 1000 ]
  then
    echo "00000000000000000000000000000${uuid_counter}"
  elif [ "$uuid_counter" -lt 10000 ]
  then
    echo "0000000000000000000000000000${uuid_counter}"
  elif [ "$uuid_counter" -lt 100000 ]
  then
    echo "000000000000000000000000000${uuid_counter}"
  else
    echo "0000000000000000000000000000${uuid_counter}"
  fi
}

for work in ./examples/data/*/*.{nes,sfc,z64,gb,d64};
do
  folder=$(basename `dirname "$work"`)
  file=$(basename -- "$work")
  base=${file%.*};
  ext=${file##*.};

  if ! $GISST_CI && [ "$folder" = "nes" ]
  then
      work_uuid=$(get_uuid_from_counter)
      uuid_counter=$((uuid_counter+1));
      "$GISST_CLI" add-work-instance --platform-name "Nintendo Entertainment System" --work-version "NTSC" --work-name "$base" \
                               --work-id "$work_uuid" --instance-id "$work_uuid" \
                               --environment-id $uuid_nes_fceumm --cwd examples/data/nes/ \
                               --content "$file"
  elif ! $GISST_CI && [ "$folder" = "c64" ]
  then
      work_uuid=$(get_uuid_from_counter)
      uuid_counter=$((uuid_counter+1));
      "$GISST_CLI" add-work-instance --platform-name "Commodore 64" --work-version "NTSC" --work-name "$base" \
                               --work-id "$work_uuid" --instance-id "$work_uuid" \
                               --environment-id $uuid_vice_x64 --cwd examples/data/c64/ \
                               --content "$file"
  elif ! $GISST_CI && [ "$folder" = "snes" ]
  then
      work_uuid=$(get_uuid_from_counter)
      uuid_counter=$((uuid_counter+1));
      "$GISST_CLI" add-work-instance --platform-name "Super Nintendo Entertainment System" --work-version "NTSC" --work-name "$base" \
                               --work-id "$work_uuid" --instance-id "$work_uuid" \
                               --environment-id $uuid_snes9x --cwd examples/data/snes/ \
                               --content "$file"
  elif [ "$folder" = "gb" ]
  then
      work_uuid=$(get_uuid_from_counter)
      uuid_counter=$((uuid_counter+1));
      "$GISST_CLI" add-work-instance --platform-name "Game Boy" --work-version "NTSC" --work-name "$base" \
                               --work-id "$work_uuid" --instance-id "$work_uuid" \
                               --environment-id $uuid_gambatte --cwd examples/data/gb/ \
                               --content "$file"
      if ! $GISST_CI; then
      instance_uuid=$(get_uuid_from_counter)
      uuid_counter=$((uuid_counter+1));
      "$GISST_CLI" add-work-instance --platform-name "Game Boy" --work-version "NTSC" --work-name "$base" \
                               --work-id "$work_uuid" --instance-id "$instance_uuid" \
                               --environment-id $uuid_sameboy --cwd examples/data/gb/ \
                               --content "$file"
      fi
  elif ! $GISST_CI && [ "$folder" = "n64" ]
  then
      work_uuid=$(get_uuid_from_counter)
      uuid_counter=$((uuid_counter+1));
      "$GISST_CLI" add-work-instance --platform-name "Nintendo 64" --work-version "NTSC" --work-name "$base" \
                               --work-id "$work_uuid" --instance-id "$work_uuid" \
                               --environment-id $uuid_n64 --cwd examples/data/n64/ \
                               --content "$file"
  fi
done

uuid_counter=10000
for work in ./examples/data/psx/*.m3u;
do
  folder=$(basename `dirname "$work"`)
  file=$(basename -- "$work")
  base=${file%.*};
  ext=${file##*.};
  if [ "$base" = "PETSCOP" ]; then
      if [ ${LOAD_PETSCOP:-1} -ne 1 ] ; then
          continue
      fi
  fi
  work_uuid=$(get_uuid_from_counter)
  uuid_counter=$((uuid_counter+1));
  EXTRA_ARGS=
  for DISC_FILE in $(cat "$work"); do
      EXTRA_ARGS="${EXTRA_ARGS} --content ${DISC_FILE}"
      DISC_EXT=${DISC_FILE##*.}
      if [ $DISC_EXT = "cue" ]; then
          for bin in $(awk -F' ' '/^FILE/ {for (i=2; i < NF; i++) { printf "%s", $i; if (i < NF-1) { printf "%s", OFS; } else { printf "\n";}}}' "examples/data/psx/$DISC_FILE"); do
              bin=${bin:1: -1}
              EXTRA_ARGS="${EXTRA_ARGS} --content ${bin}"
          done
      fi
  done
  IFS=' ' read -A extras <<< "$EXTRA_ARGS"
  "$GISST_CLI" add-work-instance --platform-name "Sony Playstation" --work-version "NTSC" --work-name "$base" \
                           --work-id "$work_uuid" --instance-id "$work_uuid" \
                           --environment-id $uuid_pcsx --cwd examples/data/psx/ \
                           --content "$file" ${extras[@]}
done
for work in examples/data/psx/*.exe; do
  folder=$(basename `dirname "$work"`)
  file=$(basename -- "$work")
  base=${file%.*};
  ext=${file##*.};
  work_uuid=$(get_uuid_from_counter)
  uuid_counter=$((uuid_counter+1));
  "$GISST_CLI" add-work-instance --platform-name "Sony Playstation" --work-version "NTSC" --work-name "$base" \
                           --work-id "$work_uuid" --instance-id "$work_uuid" \
                           --environment-id $uuid_pcsx --cwd examples/data/psx/ \
                           --content "$file"
done
uuid_psx_1=00000000000000000000000000010000
uuid_psx_2=00000000000000000000000000010001
uuid_save_1=00000000000000000000000000011000
uuid_save_2=00000000000000000000000000011001
uuid_save_3=00000000000000000000000000011002
uuid_save_4=00000000000000000000000000011003
"$GISST_CLI" save create --force-uuid "$uuid_save_1" --link "$uuid_psx_1" --file ./examples/data/psx/memcard0a.srm --name "PSX Memory Card 1a" --creator-id "$uuid_0"
"$GISST_CLI" save create --force-uuid "$uuid_save_2" --link "$uuid_psx_2" --file ./examples/data/psx/memcard0b.srm --from-save "$uuid_save_1" --name "PSX Memory Card 1b" --creator-id "$uuid_0"
"$GISST_CLI" save create --force-uuid "$uuid_save_3" --link "$uuid_psx_1" --file ./examples/data/psx/memcard0c.srm --name "PSX Memory Card 1c" --from-save "$uuid_save_2" --creator-id "$uuid_0"
"$GISST_CLI" save create --force-uuid "$uuid_save_4" --link "$uuid_psx_2" --file ./examples/data/psx/memcard1a.srm --name "PSX Memory Card 2" --creator-id "$uuid_0"

uuid_counter=12000
work_uuid=$(get_uuid_from_counter)
uuid_counter=$((uuid_counter+1));

# add a nonsensical ROM hack to the first game in the database
"$GISST_CLI" add-patch 00000000000000000000000000001000 examples/records/nes/fake_romhack.json

work_uuid=$(get_uuid_from_counter)
uuid_counter=$((uuid_counter+1));

uuid_counter=12100
work_uuid=$(get_uuid_from_counter)
uuid_counter=$((uuid_counter+1));

"$GISST_CLI" add-work-instance --platform-name "FreeDOS" --work-version "FreeDOS" --work-name "Snake" \
                         --work-id "$work_uuid" --instance-id "$work_uuid" \
                         --environment-id $uuid_v86_freedos --cwd examples/data/v86/ \
                         --content "freedos722.img"

"$GISST_CLI" state create --force-uuid "$work_uuid" --link "$work_uuid" --file ./examples/data/v86/snake_state0.v86state --name "Snake Test State" --screenshot-id "$uuid_0" --creator-id "$uuid_0"
"$GISST_CLI" replay create --force-uuid "$work_uuid" --link "$work_uuid" --file ./examples/data/v86/snake_replay0.v86replay --name "Snake Test Replay" --creator-id "$uuid_0"
replay1_uuid=$(get_uuid_from_counter)
uuid_counter=$((uuid_counter+1));
"$GISST_CLI" replay create --force-uuid "$replay1_uuid" --link "$work_uuid" --file ./examples/data/v86/snake_replay1.v86replay --name "Snake Test Replay" --creator-id "$uuid_0" --video-file ./examples/data/v86/snake_replay1.webm

# Clone the snake state
"$GISST_CLI" clone-v86 "$work_uuid" "$work_uuid"

work_uuid=$(get_uuid_from_counter)
uuid_counter=$((uuid_counter+1));

if [ ${LOAD_WIN:-1} -eq 1 ] ; then
if [ -f examples/data/v86/win31.img ]; then
"$GISST_CLI" add-work-instance --platform-name "Windows 3.1" --work-version "Windows 3.1" --work-name "Windows 3.1" \
                         --work-id "$work_uuid" --instance-id "$work_uuid" \
                         --environment-id $uuid_v86_win_31 --cwd examples/data/v86/ \
                         --content "win31.img"
fi
fi
