docker build --tag redzor/ms-deploy .
docker rm redzor/ms-deploy --force
docker run -d `
        --name ms-deploy `
        -e app_name=ms-web `
        -e host=djarviss.ru `
        -e key_file_path=/deploy/id_rsa `
        -v P:\\transfer:/deploy `
redzor/ms-deploy