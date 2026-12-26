if(kind==63){
        // Pose reaches exactly zero when the case touches any support, before
        // the action's held flag commits. The player/camera sign is immaterial.
        if(phoneLift154<=0.){
            float pane=windowImage(world,reflected,gap,.095);
            float edge=grazing*grazing;
            vec3 glass=vec3(.012,.016,.019)*(.52+.48*max(day*aperture,ceiling));
            glass+=vec3(.095,.132,.154)*pane*day*(.23+.70*edge);
            glass+=vec3(.015,.020,.026)*edge*(.1+.9*max(ceiling,day*aperture));
            result=vec4(glass,1.);return;
        }