of="label=com.docker.compose.project=$name"
containers="$(docker ps --all --quiet --filter "$of")"
if [ -n "$containers" ]; then
  docker stop -t 5 $containers
  docker rm --force --volumes $containers
fi
docker compose -p "$name" down --remove-orphans --rmi local --timeout 5
volumes="$(docker volume ls --quiet --filter "$of")"
if [ -n "$volumes" ]; then docker volume rm $volumes; fi
