#!/usr/bin/env zsh

# $Source$
# $Date$
# $Revision$

: ${BLOG0:=$(envy get global blog root)}

(( ${+functions[echodo]} )) ||. "$BLOG0/2025/08/06/src/echodo.sh"

export DEV1="$1"
if [ ! -e "$DEV1" ]
then
  echo "Device $DEV1 does not exist"
  exit 1
fi
echo "Device=$DEV1"

export HW1="$2"
if [ -z "$HW1" ]
then
  echo "Hardware ID is blank"
  exit 1
fi
echo "Hardware ID=$HW1"

export WWN1="$(lsblk -dn -o WWN $DEV1 | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
echo "WWN=$WWN1"
if [ -z "$WWN1" ]
then
  echo "WWN is blank"
  exit 1
fi

for pk1 in TRAN VENDOR MODEL SERIAL SIZE
do
  pv1="$(lsblk -dn -o $pk1 $DEV1 | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
  echodo envy set universal wwn "$WWN1" "$pk1" "$pv1"
done

echodo envy set universal wwn "$WWN1" "hardware_id" "$HW1"

# vim: set et ff=unix ft=zsh nocp sts=2 sw=2 ts=2:
